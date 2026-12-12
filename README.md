# Oopz Desktop

将 [web.oopz.cn](https://web.oopz.cn) 封装为 macOS 原生桌面应用。

本分支（`feat/tauri-2`）以 **Tauri 2 + Rust + 系统 WKWebView** 实现为主；Electron 44 实现完整保留作对照与回退，两者共用仓库但互不干扰。仓库首页（默认分支）仍展示 Electron 版 README。

## 功能（Tauri 2）

- 🎙️ **语音通话**：麦克风 / 摄像头由网页按需申请，系统 TCC 文案写在 `src-tauri/Info.plist`
- 🖥️ **屏幕共享**：由系统 WebKit 提供；WKWebView 不暴露 `display-capture` / `speaker-selection` 权限 API
- 📁 **文件下载**：先写入应用数据目录临时文件，完成后弹系统保存对话框
- 📌 **系统托盘**：关闭窗口后隐藏到菜单栏，托盘菜单可打开或退出
- 🪟 **窗口状态记忆**：位置和大小 500ms 防抖保存，恢复时校验是否仍落在显示器范围内
- 🔢 **Dock 未读徽标**：从页面标题提取未读数，显示系统徽标
- 🔒 **持久登录**：页面运行在系统 WebView 中，Cookie / 站点数据跨启动保留
- 🔗 **安全导航**：外链仅放行 `http/https/mailto/tel` 并交给系统浏览器；仅 `web.oopz.cn` / `oopz.cn` 可在应用内导航
- 🛡️ **单实例**：重复启动自动聚焦已有窗口
- ⏱️ **加载兜底**：启动时探测网络，离线加载本地 `ui/offline.html`；8 秒未加载完成强制显示窗口
- 🚫 **未移植**：自动更新、渲染进程崩溃恢复、`did-fail-load` 事件监听

## 安装

> **系统要求：macOS 13 (Ventura) 或更高版本。**

本地构建：`npm run tauri:build` 生成 DMG，双击打开后把 Oopz 拖入「应用程序」。仓库 Releases 中现有的 `Oopz-*-arm64.dmg` / `Oopz-*-x64.dmg` 仍是 Electron 版。

> **⚠️ macOS 安全提示**
> 应用未签名，没有 Apple Developer ID 证书，也没有公证（notarization）。Tauri 产物为 ad-hoc 签名，首次打开会触发 Gatekeeper 拦截；隐私授权（TCC）按 cdhash 记录，更换构建后可能重新弹麦克风授权。
>
> 解决方法（二选一）：
> 1. **推荐**：右键点击 Oopz.app → 「打开」→ 弹窗中再次点击「打开」
> 2. 进入 **系统设置 → 隐私与安全性**，找到「已阻止使用 Oopz…」的提示，点击「仍要打开」

Tauri 版暂无自动更新。新版本请到 [Releases](https://github.com/rootphantomer/Oopz_dmg/releases) 手动下载覆盖安装。

## 开发

```bash
# 安装依赖（首次，含 @tauri-apps/cli）
npm install

# 开发运行
npm run tauri:dev

# Rust 类型检查 / 单测
npm run tauri:check
npm run tauri:test
```

需要 Rust 工具链与 Xcode Command Line Tools。`tauri:test` 覆盖 URL 白名单、权限白名单与未读徽标提取（4 项）。

## 打包

```bash
npm run tauri:build            # 当前架构 .app / .dmg
npm run tauri:build:universal  # 通用二进制（x64 + arm64）
```

输出在 `src-tauri/target/<profile>/bundle/{macos,dmg}/`。通用打包前先安装目标：

```bash
rustup target add aarch64-apple-darwin x86_64-apple-darwin
```

Tauri 版尚未接入 CI / Release 流水线；tag 触发的自动发版仍只覆盖 Electron 版。

## 项目结构

```
oopz/
├── src-tauri/
│   ├── src/
│   │   ├── main.rs            # 窗口、托盘、菜单、权限、下载、徽标、离线兜底
│   │   ├── security.rs        # URL / 权限白名单（纯函数 + 单测）
│   │   └── window_state.rs    # 窗口状态持久化与多屏边界校验
│   ├── tauri.conf.json        # Tauri 2 配置（bundle / 最低系统版本）
│   ├── capabilities/
│   │   └── default.json       # 仅本地页面可用 core:default + opener:default；远程站点无 IPC 权限
│   ├── Info.plist             # 麦克风 / 摄像头 TCC 文案（构建时自动合并）
│   ├── entitlements.plist     # 音频 / 摄像头 / 网络 / 文件读写
│   ├── icons/                 # App 与托盘图标
│   ├── Cargo.toml / Cargo.lock
│   └── gen/schemas/           # Tauri CLI 生成的权限 schema
├── ui/
│   ├── index.html             # 占位前端入口
│   └── offline.html           # 离线提示页（重试目标为页面内常量）
├── main.js                    # Electron 主进程（保留）
├── lib/security.js            # Electron 侧 URL / 权限判定（保留）
├── offline.html               # Electron 侧离线页（保留）
├── scripts/                   # Electron 侧检查 / 冒烟 / 图标脚本（保留）
└── .github/workflows/         # Electron 侧 CI 与 Release（保留）
```

窗口状态文件位于 `~/Library/Application Support/Oopz/window-state.json`，可手动删除恢复默认窗口大小。

## 自定义图标

Tauri 版替换 `src-tauri/icons/` 下的文件：

| 文件 | 用途 | 规格 |
|------|------|------|
| `icon.png` | App 图标源文件 | 1024x1024 PNG 推荐 |
| `icon.icns` | macOS App 图标 | 由 icon.png 转换为 icns |
| `trayTemplate.png` | 托盘图标 | 16x16 黑色模板图标 |
| `trayTemplate@2x.png` | 托盘图标 Retina | 32x32 黑色模板图标 |

托盘图标依赖 `Template` 命名让 macOS 自动反色；代码里另用 Tauri 的 `icon_templated` 显式声明为模板图，避免打包后资源名变化导致失效。

Electron 版图标仍在 `assets/`，生成方式：

```bash
python3 scripts/gen_icons.py
iconutil -c icns assets/icon.iconset -o assets/icon.icns
```

## 与 Electron 版的差异

| 能力 | Tauri 2（本分支主线） | Electron 44（保留实现） |
|------|----------------------|--------------------------|
| WebView | 系统 WKWebView，不随应用打包 | Chromium，随应用打包 |
| 自动更新 | 未移植，手动下载 | `electron-updater`，未签名时安装可能失败 |
| 屏幕共享 | 系统 WebKit 自行处理 | 15+ 系统选择器，13/14 共享主屏 |
| 崩溃恢复 | 无等价 API | 渲染进程崩溃自动重试，60s 内最多 3 次 |
| 离线检测 | 启动时 DNS + TCP 探测，加载本地离线页 | `did-fail-load` 事件触发离线页 |
| 下载 | 临时文件 + 系统保存对话框 | 直接下载到默认目录 + 保存对话框 |
| 最低系统版本 | macOS 13 | macOS 13 |
| 打包 | Tauri CLI（`.app` / `.dmg`） | electron-builder（x64 + arm64 DMG） |

## Electron 版（保留）

开发、打包与发布命令保持原样：

```bash
npm start          # 开发运行
npm run check      # 语法检查 + 权限矩阵断言
npm run test:smoke # 离线页冒烟测试
npm run build      # 仅生成 .app 目录
npm run build:dmg  # 生成 x64 + arm64 DMG
```

发布仍由 tag 触发：

```bash
git tag v1.x.y
git push origin v1.x.y
```

CI 构建双架构 DMG 并上传 `latest-mac.yml` + blockmap，创建 GitHub Release。自动安装能否成功取决于代码签名（见上文）。

## 技术栈

- 主线：[Tauri](https://v2.tauri.app/) 2 + Rust 1.77+，系统 WKWebView
- 保留：[Electron](https://www.electronjs.org/) 44 + [electron-builder](https://www.electronjs.org/builder) 26 + [electron-updater](https://github.com/electron-userland/electron-builder/tree/master/packages/electron-updater) 6
- 目标平台：macOS（x64 + arm64）
