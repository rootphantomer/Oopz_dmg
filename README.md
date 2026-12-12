# Oopz Desktop

将 [web.oopz.cn](https://web.oopz.cn) 封装为 macOS 原生桌面应用。

## 功能

- 🎙️ **语音通话**：自动授权麦克风与摄像头，网页按需申请，不提前打扰
- 🖥️ **屏幕共享**：权限已放行；macOS 15+ 使用系统选择器，macOS 13/14 共享主屏
- 🔄 **自动更新**：启动后静默检查更新，后台下载完成后推送通知。⚠️ 应用未签名，自动安装可能失败（见下方「关于自动更新」），失败时请手动下载新版
- 📡 **断网提示**：网络断开时显示离线页面，恢复网络后可一键重新连接回首页
- 📁 **文件下载**：下载文件时弹出保存对话框，不静默丢失
- 📌 **系统托盘**：关闭窗口后最小化到菜单栏，后台运行
- 🪟 **窗口状态记忆**：窗口位置和大小实时保存（防抖），崩溃后也能恢复
- 🔢 **Dock 未读徽标**：标题含未读数时，Dock 图标显示红色角标
- ⏱️ **加载超时保护**：8 秒未加载完成强制显示窗口，避免无限白屏
- 🛡️ **崩溃自动恢复**：渲染进程崩溃时自动重试（60 秒内最多 3 次），防止无限循环
- 🔒 **持久登录**：Cookie/Session 持久化，重启不丢失登录态
- 🔗 **安全导航**：外部链接自动用系统浏览器打开，仅限 oopz.cn 域名
- 🎨 **原生菜单**：屏蔽 Electron 默认菜单与开发者工具入口
- 🚫 **单实例锁**：防止重复启动，已有窗口时自动聚焦

## 安装

> **📋 系统要求：macOS 13 (Ventura) 或更高版本**
>
> 自 v1.3.0 起，内核升级至 Electron 44，最低系统版本由 macOS 10.15 提升至 **macOS 13**。
> macOS 12 及更早的系统请继续使用 [v1.2.2](https://github.com/rootphantomer/Oopz_dmg/releases/tag/v1.2.2)——v1.3.0 起在 macOS 12 上无法启动（应用 bundle 的 `LSMinimumSystemVersion` 为 `13.0`）。

下载 DMG 后，双击打开，将 Oopz 拖入「应用程序」文件夹。

> **⚠️ macOS 安全提示**
> 本应用**未签名**：既没有 Apple Developer ID 证书，也没有做 ad-hoc 重签。因此：
> - 打包配置里的 `hardenedRuntime` 与 `entitlements` 因缺少证书被跳过，实际**未生效**；
> - 没有 Apple 公证（notarization），首次打开时 Gatekeeper 会拦截；
> - 未签名应用的隐私授权（TCC）按 cdhash 记录，更换构建后可能重新弹麦克风授权。
>
> 解决方法（二选一）：
> 1. **推荐**：右键点击 Oopz.app → 选择「打开」→ 在弹窗中再次点击「打开」
> 2. 进入 **系统设置 → 隐私与安全性**，找到「已阻止使用 Oopz…」的提示，点击「仍要打开」

### 关于自动更新

`electron-updater` 在 macOS 上依赖 Squirrel.Mac 安装更新，而 Squirrel 要求新版本满足当前应用的代码签名要求。本应用未签名，因此「下载完成 → 点击重启安装」这一步可能失败，且失败只会写进日志、界面上没有提示。

如果重启后版本号没有变化，请直接到 [Releases](https://github.com/rootphantomer/Oopz_dmg/releases) 手动下载覆盖安装。

## 下载

前往 [Releases](https://github.com/rootphantomer/Oopz_dmg/releases) 下载最新版本。

| 文件 | 架构 | 适用机型 |
|------|------|----------|
| `Oopz-*-arm64.dmg` | Apple Silicon (arm64) | M1 / M2 / M3 / M4 系列 Mac |
| `Oopz-*-x64.dmg` | Intel (x64) | Intel 芯片 Mac |

## 开发

```bash
# 安装依赖（首次）
npm install

# 开发运行
npm start

# 语法检查（含 offline.html 内联脚本）
npm run check

# 离线页冒烟测试
npm run test:smoke
```

## 打包

```bash
npm run build      # 仅生成 .app 目录（最快，用于自测）
npm run build:dmg  # 生成 DMG 安装包（x64 + arm64）
```

输出在 `dist/` 目录。

## 发布

通过 Git Tag 触发 GitHub Actions 自动构建并发布 Release：

```bash
git tag v1.x.y
git push origin v1.x.y
```

CI 会自动：
1. 构建 arm64 + x64 双架构 DMG（单次构建，不分步运行）
2. 上传 DMG 安装包及自动更新元数据（`latest-mac.yml` + 增量包）
3. 创建 GitHub Release 并生成更新日志

发布后，存量用户启动 App 后会静默检测到新版本并自动下载（能否自动安装取决于代码签名，见上文「关于自动更新」）。

## 项目结构

```
oopz/
├── main.js              # Electron 主进程（窗口、托盘、权限、自动更新、离线页、文件下载、Dock 徽标）
├── preload.js           # 预加载脚本（安全隔离）
├── lib/
│   └── security.js      # URL / 权限判定（纯函数，可单测）
├── offline.html         # 离线提示页（loadFile 加载，重试目标为页面内常量）
├── package.json         # 项目配置 & electron-builder 配置
├── build/
│   └── entitlements.mac.plist  # hardened runtime entitlement（JIT / 网络 / 文件选择）
├── scripts/
│   ├── gen_icons.py           # 图标生成脚本
│   ├── check-offline.js       # offline.html 内联脚本语法校验
│   ├── check-permissions.js   # 权限矩阵 / URL 白名单断言
│   ├── smoke-offline.js       # 离线页冒烟测试（Electron 内跑）
│   ├── check-fuses.js         # 校验打包产物的 Electron Fuses
│   └── check-boot.js          # 启动打包产物确认不崩
├── .github/
│   └── workflows/
│       ├── ci.yml       # push/PR 验证（check + smoke + build + fuses + boot）
│       └── release.yml  # tag 触发 → 构建 DMG → 发 Release
├── assets/
│   ├── icon.icns              # macOS App 图标
│   ├── icon.png               # 512x512 PNG 图标
│   ├── trayTemplate.png       # 托盘图标 16x16（自动适配深/浅色）
│   └── trayTemplate@2x.png   # 托盘图标 32x32（Retina）
```

> 窗口状态文件位于 `~/Library/Application Support/Oopz/window-state.json`，可手动删除恢复默认窗口大小。

## 自定义图标

替换 `assets/` 下的图标文件即可：

| 文件 | 用途 | 规格 |
|------|------|------|
| `icon.png` | App 图标源文件 | 512x512 或 1024x1024 PNG |
| `icon.icns` | macOS App 图标 | 可由 icon.png 自动生成 |
| `trayTemplate.png` | 托盘图标 | 16x16 黑色模板图标 |
| `trayTemplate@2x.png` | 托盘图标 Retina | 32x32 黑色模板图标 |

> 托盘图标使用 Template 命名（文件名含 `Template`），macOS 会自动根据深色/浅色模式反色。

重新生成 `.icns`：

```bash
# 1. 替换 assets/icon.png 为你的图标（1024x1024 推荐）
# 2. 运行生成脚本
python3 scripts/gen_icons.py
# 3. 转换 icns
iconutil -c icns assets/icon.iconset -o assets/icon.icns
```

## 技术栈

- [Electron](https://www.electronjs.org/) 44
- [electron-builder](https://www.electronjs.org/builder) 26
- [electron-updater](https://github.com/electron-userland/electron-builder/tree/master/packages/electron-updater) 6
- 目标平台：macOS（x64 + arm64）

## Tauri 2 分支（`feat/tauri-2`）

同一仓库内的另一套实现：Tauri 2 + Rust 后端 + 系统 WKWebView，前端仍全部由 `web.oopz.cn` 提供。Electron 脚本保持原样，两者互不影响。

```bash
npm install                    # 安装 @tauri-apps/cli
npm run tauri:dev              # 开发运行
npm run tauri:check            # cargo check --all-targets
npm run tauri:test             # 4 个纯函数单测（URL / 权限 / 徽标）
npm run tauri:build            # 打包 .app / .dmg（当前架构）
npm run tauri:build:universal  # 通用二进制；先执行两条 rustup target add
```

通用打包需先安装目标：`rustup target add aarch64-apple-darwin x86_64-apple-darwin`。

代码入口：`src-tauri/src/main.rs`（窗口、托盘、菜单、权限、下载、徽标）；`src-tauri/src/security.rs`（URL / 权限白名单，含单测）；`src-tauri/src/window_state.rs`（窗口状态持久化）；`ui/offline.html`（离线页）。

已移植：单实例、托盘隐藏 / 退出、窗口状态（500ms 防抖 + 多屏边界校验）、白名单导航与外链、麦克风 / 摄像头权限、下载保存对话框、Dock 未读徽标、登录态持久化、8 秒强制显示、离线页、原生菜单。

与 Electron 版的已知差异：

- 自动更新未移植，更新仍需到 Releases 手动下载。
- WKWebView 不提供 `display-capture` / `speaker-selection` 权限 API，屏幕共享与输出设备选择交给系统 WebKit 自身处理。
- 渲染进程崩溃恢复与 `did-fail-load` 无直接等价 API；启动时改用 DNS + TCP 探测判断网络，离线时加载 `ui/offline.html`。
- 下载先落到应用数据目录的临时文件，完成后弹系统保存对话框，不再静默写入下载目录。
- 最低系统版本同为 macOS 13。
