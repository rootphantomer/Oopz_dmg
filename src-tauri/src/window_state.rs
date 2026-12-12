//! 窗口状态持久化：与 Electron 版行为一致——
//! 位置/大小防抖 500ms 写入 JSON，恢复时校验尺寸下限与坐标是否仍在某块显示器内。

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize};

const MIN_WIDTH: u32 = 400;
const MIN_HEIGHT: u32 = 300;
const DEFAULT_WIDTH: u32 = 1280;
const DEFAULT_HEIGHT: u32 = 820;
const SAVE_DEBOUNCE_MS: u64 = 500;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct WindowState {
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub x: Option<i32>,
    #[serde(default)]
    pub y: Option<i32>,
}

impl Default for WindowState {
    fn default() -> Self {
        Self {
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            x: None,
            y: None,
        }
    }
}

fn state_path(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_data_dir()
        .ok()
        .map(|dir| dir.join("window-state.json"))
}

fn position_on_screen(app: &AppHandle, x: i32, y: i32, width: u32, height: u32) -> bool {
    let Ok(monitors) = app.available_monitors() else {
        return false;
    };
    monitors.iter().any(|monitor| {
        let origin = monitor.position();
        let size = monitor.size();
        let left = i64::from(origin.x);
        let top = i64::from(origin.y);
        let right = left + i64::from(size.width);
        let bottom = top + i64::from(size.height);
        i64::from(x) >= left
            && i64::from(y) >= top
            && i64::from(x) + i64::from(width) <= right
            && i64::from(y) + i64::from(height) <= bottom
    })
}

/// 读取已保存的窗口状态；文件缺失、损坏或坐标已不在任何显示器内时回退默认值。
pub fn load(app: &AppHandle) -> WindowState {
    let Some(path) = state_path(app) else {
        return WindowState::default();
    };
    let Ok(raw) = std::fs::read_to_string(&path) else {
        return WindowState::default();
    };
    let Ok(mut state) = serde_json::from_str::<WindowState>(&raw) else {
        return WindowState::default();
    };

    if state.width < MIN_WIDTH || state.height < MIN_HEIGHT {
        return WindowState::default();
    }

    // 多屏断开后旧坐标会指向屏幕外：坐标无效时只保留尺寸，让系统重新摆放。
    if let (Some(x), Some(y)) = (state.x, state.y) {
        if !position_on_screen(app, x, y, state.width, state.height) {
            state.x = None;
            state.y = None;
        }
    }

    state
}

/// 立即把当前窗口 bounds 写入磁盘（主线程调用）。
pub fn save(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let (Ok(position), Ok(size)) = (window.inner_position(), window.inner_size()) else {
        return;
    };
    let Some(path) = state_path(app) else {
        return;
    };
    let Some(parent) = path.parent() else {
        return;
    };
    let state = WindowState {
        width: size.width,
        height: size.height,
        x: Some(position.x),
        y: Some(position.y),
    };
    let Ok(json) = serde_json::to_string(&state) else {
        return;
    };
    let _ = std::fs::create_dir_all(parent);
    let _ = std::fs::write(path, json);
}

/// 把已保存的状态应用到窗口（创建后、显示前调用）。
pub fn apply(window: &tauri::WebviewWindow, state: &WindowState) {
    let _ = window.set_size(PhysicalSize::new(state.width, state.height));
    if let (Some(x), Some(y)) = (state.x, state.y) {
        let _ = window.set_position(PhysicalPosition::new(x, y));
    }
}

/// 防抖保存：连续 resize/move 只写最后一次（与 Electron 版 500ms 防抖一致）。
pub fn schedule_save(app: &AppHandle) {
    static GENERATION: AtomicU64 = AtomicU64::new(0);
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let handle = app.clone();

    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(SAVE_DEBOUNCE_MS));
        if GENERATION.load(Ordering::SeqCst) != generation {
            return;
        }
        let inner = handle.clone();
        let _ = handle.run_on_main_thread(move || save(&inner));
    });
}
