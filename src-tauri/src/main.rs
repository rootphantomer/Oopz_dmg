mod security;
mod window_state;

use std::collections::HashMap;
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tauri::image::Image;
use tauri::menu::{MenuBuilder, MenuItemBuilder, PredefinedMenuItem, SubmenuBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::webview::{
    DownloadEvent, NewWindowResponse, PageLoadEvent, PermissionKind, PermissionResponse,
    WebviewWindowBuilder,
};
use tauri::{AppHandle, Manager, RunEvent, WebviewUrl, WindowEvent};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;
use url::Url;

const APP_URL: &str = "https://web.oopz.cn";
const OFFLINE_ASSET: &str = "offline.html";
const OFFLINE_PREFIX: &str = "tauri://localhost/";

static QUITTING: AtomicBool = AtomicBool::new(false);
type PendingDownloads = Arc<Mutex<HashMap<String, Vec<PathBuf>>>>;

// ── 工具函数 ────────────────────────────────────────────────────────────
fn open_external(app: &AppHandle, raw: &str) {
    if !security::is_allowed_external_url(raw) {
        eprintln!("[navigation] blocked external URL: {raw}");
        return;
    }
    if let Err(err) = app.opener().open_url(raw.to_string(), None::<&str>) {
        eprintln!("[navigation] failed to open external URL: {err}");
    }
}

fn show_main(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else { return };
    if window.is_minimized().unwrap_or(false) {
        let _ = window.unminimize();
    }
    let _ = window.show();
    let _ = window.set_focus();
}

fn quit(app: &AppHandle) {
    QUITTING.store(true, Ordering::SeqCst);
    window_state::save(app);
    app.exit(0);
}

/// 兼容 Electron 版的 `/[(（[【]\s*(\d+\+?)\s*[)）\]】]/`，例如 `(3)` / `【12+】`。
fn badge_from_title(title: &str) -> Option<String> {
    let chars: Vec<char> = title.chars().collect();
    for (i, &open) in chars.iter().enumerate() {
        let close = match open {
            '(' => ')',
            '[' => ']',
            '（' => '）',
            '【' => '】',
            _ => continue,
        };
        let tail: Vec<char> = chars[i + 1..].iter().copied().collect();
        let start = tail.iter().position(|c| !c.is_whitespace()).unwrap_or(tail.len());
        let digits = tail[start..].iter().take_while(|c| c.is_ascii_digit()).count();
        if digits == 0 { continue }
        let mut end = start + digits;
        if tail.get(end) == Some(&'+') { end += 1; }
        if tail.get(end) == Some(&close) {
            return Some(tail[start..end].iter().collect());
        }
    }
    None
}

/// 启动时快速探测主域名是否可达。WKWebView 没有 Electron 的 did-fail-load，
/// 首次加载失败时至少能落到离线页，而不是一个纯白窗口。
fn network_reachable() -> bool {
    let Ok(addrs) = ("web.oopz.cn", 443).to_socket_addrs() else { return false };
    addrs.into_iter().any(|addr| {
        TcpStream::connect_timeout(&addr, Duration::from_secs(2)).is_ok()
    })
}

// ── 菜单 / 托盘 ─────────────────────────────────────────────────────────
fn setup_app_menu(app: &AppHandle) -> tauri::Result<()> {
    // debug 构建保留系统默认菜单，便于调试（对应 Electron 的 NODE_ENV=development）
    if cfg!(debug_assertions) { return Ok(()) }

    let app_menu = SubmenuBuilder::new(app, "Oopz")
        .about_with_text("关于 Oopz", None)
        .separator()
        .hide_with_text("隐藏 Oopz")
        .hide_others_with_text("隐藏其他")
        .show_all_with_text("全部显示")
        .separator()
        .quit_with_text("退出 Oopz")
        .build()?;
    let edit_menu = SubmenuBuilder::new(app, "编辑")
        .undo_with_text("撤销")
        .redo_with_text("重做")
        .separator()
        .cut_with_text("剪切")
        .copy_with_text("复制")
        .paste_with_text("粘贴")
        .select_all_with_text("全选")
        .build()?;
    let window_menu = SubmenuBuilder::new(app, "窗口")
        .minimize_with_text("最小化")
        .maximize_with_text("缩放")
        .separator()
        .close_window_with_text("关闭窗口")
        .build()?;

    let menu = MenuBuilder::new(app)
        .item(&app_menu)
        .item(&edit_menu)
        .item(&window_menu)
        .build()?;
    app.set_menu(menu)?;
    Ok(())
}

fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let open_item = MenuItemBuilder::with_id("tray-open", "打开 Oopz").build(app)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItemBuilder::with_id("tray-quit", "退出").build(app)?;
    let menu = MenuBuilder::new(app)
        .items(&[&open_item, &separator, &quit_item])
        .build()?;

    app.on_menu_event(|app, event| match event.id().as_ref() {
        "tray-open" => show_main(app),
        "tray-quit" => quit(app),
        _ => {}
    });

    // 与 Electron 版相同：显式 setTemplateImage(true)，避免打包后资源名变化导致深色模式图标不可见
    let icon = Image::from_bytes(include_bytes!("../icons/trayTemplate.png"))?;
    TrayIconBuilder::with_id("main")
        .icon_templated(icon)
        .tooltip("Oopz")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                let Some(window) = app.get_webview_window("main") else { return };
                if window.is_visible().unwrap_or(false) {
                    let _ = window.hide();
                } else {
                    show_main(&app);
                }
            }
        })
        .build(app)?;
    Ok(())
}

// ── 主窗口 ──────────────────────────────────────────────────────────────
fn create_window(app: &AppHandle, pending: PendingDownloads) -> tauri::Result<()> {
    let state = window_state::load(app);
    let start_url = if network_reachable() {
        WebviewUrl::External(Url::parse(APP_URL).expect("APP_URL 必须是合法 URL"))
    } else {
        WebviewUrl::App(OFFLINE_ASSET.into())
    };

    let nav_app = app.clone();
    let new_window_app = app.clone();
    let download_app = app.clone();
    let pending_for_download = pending.clone();

    let window = WebviewWindowBuilder::new(app, "main", start_url)
        .title("Oopz")
        .inner_size(state.width as f64, state.height as f64)
        .min_inner_size(800.0, 600.0)
        .visible(false)
        // Electron will-navigate：白名单域名留在窗口内，其余交给系统浏览器
        .on_navigation(move |url| {
            let raw = url.as_str();
            if raw.starts_with(OFFLINE_PREFIX) || security::is_allowed_app_url(raw) {
                return true;
            }
            open_external(&nav_app, raw);
            false
        })
        // Electron setWindowOpenHandler：始终 deny，白名单域名改为当前窗口导航
        .on_new_window(move |url, _features| {
            let raw = url.as_str();
            if security::is_allowed_app_url(raw) {
                if let Some(window) = new_window_app.get_webview_window("main") {
                    let _ = window.navigate(url.clone());
                }
            } else {
                open_external(&new_window_app, raw);
            }
            NewWindowResponse::Deny
        })
        // WKWebView 只会对摄像头/麦克风走 macOS 权限回调；其余权限默认拒绝。
        .on_permission_request(|webview, kind| {
            let origin = webview.url().map(|url| url.to_string()).unwrap_or_default();
            if !security::is_trusted_origin(&origin) {
                return PermissionResponse::Deny;
            }
            match kind {
                PermissionKind::Microphone | PermissionKind::Camera => PermissionResponse::Allow,
                _ => PermissionResponse::Deny,
            }
        })
        .on_page_load(|window, payload| {
            if matches!(payload.event(), PageLoadEvent::Finished) {
                let _ = window.show();
            }
        })
        .on_document_title_changed(|window, title| {
            let _ = window.set_badge_label(badge_from_title(&title));
        })
        // macOS 版 DownloadEvent::Finished 不返回路径，所以先下载到临时目录，
        // 用户选好保存位置后再搬过去（Electron 版是下载前弹保存框）。
        .on_download(move |_webview, event| match event {
            DownloadEvent::Requested { url, destination } => {
                let name = url
                    .path_segments()
                    .and_then(|segments| segments.filter(|s| !s.is_empty()).last())
                    .and_then(|s| Path::new(s).file_name())
                    .and_then(|s| s.to_str())
                    .unwrap_or("download")
                    .to_string();
                let nanos = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0);
                let dir = download_app
                    .path()
                    .app_data_dir()
                    .unwrap_or_else(|_| PathBuf::from("/tmp"))
                    .join("downloads");
                let temp = dir.join(format!("{nanos}-{name}"));
                let _ = std::fs::create_dir_all(&dir);
                pending_for_download
                    .lock()
                    .expect("download mutex poisoned")
                    .entry(url.to_string())
                    .or_default()
                    .push(temp.clone());
                *destination = temp;
                true
            }
            DownloadEvent::Finished { url, success, .. } => {
                let temp = pending_for_download
                    .lock()
                    .expect("download mutex poisoned")
                    .get_mut(url.as_str())
                    .and_then(|queue| if queue.is_empty() { None } else { Some(queue.remove(0)) });
                if let Some(temp) = temp {
                    if success {
                        let name = temp
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("download")
                            .to_string();
                        download_app
                            .dialog()
                            .file()
                            .set_file_name(name)
                            .save_file(move |chosen| {
                                match chosen.and_then(|path| path.into_path().ok()) {
                                    Some(target) => {
                                        if let Err(err) = std::fs::copy(&temp, &target)
                                            .and_then(|_| std::fs::remove_file(&temp))
                                        {
                                            eprintln!("[download] 保存失败: {err}");
                                        }
                                    }
                                    None => {
                                        let _ = std::fs::remove_file(&temp);
                                    }
                                }
                            });
                    } else {
                        let _ = std::fs::remove_file(&temp);
                    }
                }
                false
            }
            _ => false,
        })
        .build()?;

    window_state::apply(&window, &state);

    let close_app = app.clone();
    let close_window = window.clone();
    window.on_window_event(move |event| match event {
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            if !QUITTING.load(Ordering::SeqCst) {
                window_state::save(&close_app);
                let _ = close_window.hide();
            }
        }
        WindowEvent::Resized(_) | WindowEvent::Moved(_) => {
            window_state::schedule_save(&close_app);
        }
        _ => {}
    });

    // 加载超过 8 秒仍未完成：强制显示窗口（避免一直白屏）
    let timer_app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(8));
        let app = timer_app.clone();
        let _ = timer_app.run_on_main_thread(move || {
            if let Some(window) = app.get_webview_window("main") {
                if !QUITTING.load(Ordering::SeqCst) && !window.is_visible().unwrap_or(false) {
                    let _ = window.show();
                }
            }
        });
    });

    Ok(())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main(app)))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            setup_app_menu(app.handle())?;
            setup_tray(app.handle())?;
            create_window(app.handle(), Arc::new(Mutex::new(HashMap::new())))?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("failed to build Tauri app")
        .run(|app, event| match event {
            // 点击 Dock 图标且没有可见窗口时，重新显示主窗口
            RunEvent::Reopen { .. } => show_main(app),
            RunEvent::ExitRequested { .. } => {
                QUITTING.store(true, Ordering::SeqCst);
                window_state::save(app);
            }
            _ => {}
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn badge_matches_electron_regex() {
        assert_eq!(badge_from_title("Oopz (3)"), Some("3".into()));
        assert_eq!(badge_from_title("Oopz [12+]"), Some("12+".into()));
        assert_eq!(badge_from_title("Oopz （3）"), Some("3".into()));
        assert_eq!(badge_from_title("Oopz 【12+】"), Some("12+".into()));
        assert_eq!(badge_from_title("Oopz ( )"), None);
        assert_eq!(badge_from_title("Oopz 3"), None);
    }
}
