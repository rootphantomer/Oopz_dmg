<div align="center">
  <p><strong>Oopz Desktop</strong></p>
  <p>把 <a href="https://web.oopz.cn">web.oopz.cn</a> 装进一个 macOS 原生窗口。语音、屏幕共享、组队广场与登录态留在同一个应用里。</p>
  <p>
    <a href="https://github.com/rootphantomer/Oopz_dmg/releases"><img src="https://img.shields.io/github/v/release/rootphantomer/Oopz_dmg?style=flat-square" alt="Latest release" /></a>
    <a href="https://github.com/rootphantomer/Oopz_dmg/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/rootphantomer/Oopz_dmg/ci.yml?branch=main&style=flat-square" alt="CI status" /></a>
    <img src="https://img.shields.io/badge/macOS-13%2B-blue?style=flat-square" alt="macOS 13 or newer" />
    <img src="https://img.shields.io/badge/macOS-11%2B%20legacy-orange?style=flat-square" alt="macOS 11+ legacy build" />
    <img src="https://img.shields.io/badge/Electron-45-0a9b8f?style=flat-square" alt="Electron 45" />
    <img src="https://img.shields.io/badge/license-MIT-green?style=flat-square" alt="MIT license" />
  </p>
  <p><a href="assets/readme-hero.jpg"><img src="assets/readme-hero.jpg" width="900" alt="Oopz Desktop 显示游戏社区、组队广场与热门推荐" /></a></p>
  <p><sub>真实界面：游戏社区、组队广场、热门推荐与麦克风 / 共享入口都在一个原生窗口里。</sub></p>
</div>

Oopz Desktop 是一个 Electron 壳，只负责窗口、权限、托盘、更新与文件下载；业务界面全部交给 `web.oopz.cn`。本文件覆盖安装、开发、打包、发布与已知限制。

## 为什么是 Oopz Desktop？

<table>
  <tr>
    <td width="50%" valign="top">
      <p><strong>登录态是持久的。</strong> 所有窗口与 session 都使用 <code>persist:oopz</code> 分区，Cookie、SessionStorage 与 IndexedDB 跨启动保留。重启应用不会退回登录页。</p>
    </td>
    <td width="50%" valign="top">
      <p><strong>权限按需申请。</strong> 来源必须是 <code>https:</code> 且主机名精确命中 <code>oopz.cn</code> / <code>web.oopz.cn</code>；麦克风、摄像头、屏幕共享等权限由页面使用时触发，不由壳提前弹出。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <p><strong>窗口不打扰。</strong> 关闭窗口即隐藏到菜单栏托盘；位置与大小防抖保存并在下次启动时校验屏幕范围；Dock 角标读取标题里的未读数；渲染进程崩溃会在 60 秒内最多自动恢复 3 次。</p>
    </td>
    <td width="50%" valign="top">
      <p><strong>边界写得清楚。</strong> 外链交给系统浏览器且协议白名单只含 http / https / mailto / tel；页面导航只在 Oopz 域名内跳转；断网显示本地离线页，重试固定回首页。</p>
    </td>
  </tr>
</table>

**单窗口。** `setWindowOpenHandler` 一律拒绝新窗口；白名单域名通过 `loadURL()` 留在当前窗口，其他链接才交给系统浏览器。**屏幕共享按系统能力回退：** macOS 15+ 使用系统选择器，13/14 回退为共享第一块屏幕。**诚实说明限制：** 应用未签名，自动更新、TCC 授权、entitlements 的实际状态都在下文写明，不做「已签名」的假象。

## 安装

| 平台 | 包 | 说明 |
| --- | --- | --- |
| macOS 13+（Apple Silicon） | `Oopz-*-arm64.dmg` | M1 / M2 / M3 / M4，现版 Electron 45 |
| macOS 13+（Intel） | `Oopz-*-x64.dmg` | Intel Mac，现版 Electron 45 |
| macOS 11 / 12（Apple Silicon） | `Oopz-*-arm64-macos11.dmg` | Electron 37 legacy 包 |
| macOS 11 / 12（Intel） | `Oopz-*-x64-macos11.dmg` | Electron 37 legacy 包 |

从 [Releases](https://github.com/rootphantomer/Oopz_dmg/releases) 下载对应架构和系统版本的 DMG，双击打开后把 Oopz 拖进「应用程序」。现版最低系统版本来自 Electron 45 的 `LSMinimumSystemVersion = 13.0`；legacy 包由 Electron 37.10.3 构建，`LSMinimumSystemVersion = 11.0`。macOS 10.15 及更早系统仍请使用 [v1.2.2](https://github.com/rootphantomer/Oopz_dmg/releases/tag/v1.2.2)。

两套包共用 `cn.oopz.app` 作为 appId，同时安装会互相覆盖，请按系统版本二选一。

> **macOS 安全提示**
> 本应用**未签名**，也没有 Apple 公证。打包配置里的 `hardenedRuntime` 与 `entitlements` 因缺少 Developer ID 证书被 electron-builder 跳过，实际并未生效；隐私授权（TCC）按 cdhash 记录，换构建后可能重新弹窗。
>
> 1. 推荐：右键 `Oopz.app` → 「打开」→ 弹窗中再次「打开」。
> 2. 或进入「系统设置 → 隐私与安全性」，找到被阻止的 Oopz 提示并点「仍要打开」。

### 关于自动更新

`electron-updater` 在 macOS 上依赖 Squirrel.Mac，而 Squirrel 要求更新包满足当前应用的签名要求。ad-hoc / 未签名构建的 cdhash 每次都会变，因此「下载完成 → 重启安装」可能停在最后一步，且错误只写入日志。若重启后版本号没变，请直接到 [Releases](https://github.com/rootphantomer/Oopz_dmg/releases) 手动下载覆盖安装。

macOS 11 / 12 的 legacy 包**明确禁用自动更新**：它与现版共用同一个 release，但最低系统不同，自动拉取 `latest-mac.yml` 会下到 macOS 13 现版。升级 legacy 包需手动下载新的 `-macos11.dmg`。

## 快速开始

1. 下载与机型匹配的 DMG，安装到「应用程序」。
2. 首次打开按上面的安全提示放行 Gatekeeper。
3. 登录 Oopz；麦克风、摄像头、屏幕共享由网页按需申请，首次使用会弹 macOS 系统授权框。
4. 关闭窗口只是隐藏到托盘；需要真正退出时使用应用菜单「退出」。
5. 断开网络时会看到本地离线页；点「重试」回到 `https://web.oopz.cn/`。

## 功能

### 语音、视频与屏幕共享

权限判定集中在 `lib/security.js`，是纯函数并由 `scripts/check-permissions.js` 断言。来源必须精确匹配 Oopz 域名；放行项为 `media`、`display-capture`、`speaker-selection`、`notifications`、`clipboard-sanitized-write`、`fullscreen`，其余一律拒绝。`setPermissionRequestHandler` 与 `setPermissionCheckHandler` 同时挂载，避免出现「检查通过、请求被拒」。Electron 层放行不等于拿到硬件，麦克风 / 摄像头 / 录屏仍由 macOS TCC 把关。

### 窗口与托盘

窗口位置写入 `~/Library/Application Support/Oopz/window-state.json`（路径在 `app.whenReady()` 后才求值）；尺寸需 ≥ 400×300，坐标必须用 `screen.getAllDisplays()` 校验仍落在某块显示器内。托盘使用 `assets/trayTemplate.png` + `setTemplateImage(true)`，随深浅模式自动反色。标题里的 `(3)`、`[12+]`、`（3）`、`【12+】` 会转成 Dock 未读角标。

### 下载、通知与离线

下载走 `will-download`，弹出系统保存对话框，不静默丢弃。更新检查在非 development 模式延迟 10 秒启动，下载完成后发系统通知，点击通知触发安装。离线页由 `loadFile()` 加载真实的 `offline.html`，重试目标是页面内常量，不接收外部参数；`file://` 加载失败时回退到 `loadURL()`，并由 `offlinePageBroken` 标志避免死循环。

## 从源码构建

要求：macOS 13+、Node 22（CI 使用 22）、npm。

```sh
git clone https://github.com/rootphantomer/Oopz_dmg
cd Oopz_dmg
npm ci
npm install-scripts approve electron   # 若 npm 拦截了安装脚本
node node_modules/electron/install.js  # 上面未执行时补下载 Electron 二进制
npm start
```

常用命令：

```sh
npm run check          # main.js / preload.js 语法 + offline.html 内联脚本 + 权限矩阵断言
npm run test:smoke     # Electron 内跑离线页冒烟测试
npm run build          # electron-builder --mac dir，最快自测
npm run build:dmg      # 输出 x64 + arm64 DMG（实际发布用）
npm run test:fuses     # 校验打包产物的 Electron Fuses
npm run test:boot      # 启动打包产物 8 秒，确认不崩
npm run clean          # 清理 node_modules 与 dist
```

> `npm run build` 只做验证，不作为常规检查的一部分；所有需求完成并明确确认后再执行。

### 发布

```sh
git tag v1.x.y
git push origin v1.x.y
```

tag push 触发 `.github/workflows/release.yml`：先构建现版 Electron 45 双架构 DMG，再临时切到 Electron 37.10.3 构建 macOS 11 legacy 双架构 DMG（产物带 `-macos11` 后缀，自动更新关闭），两套 DMG、`.blockmap` 与各自的更新描述文件一起发到同一个 GitHub Release。`ci.yml` 在任意分支 push / PR 上跑 `check → test:smoke → build → test:fuses → test:boot`，只验证不发版。所有 `actions/*` 都 pin 到 commit SHA，改动时须同步注释。

## 安全

- 默认拒绝：来源必须是 `https:` + `oopz.cn` / `web.oopz.cn`，精确匹配主机名，`web.oopz.cn.evil.com` 一类会被拒。
- 外部协议白名单：`http:` / `https:` / `mailto:` / `tel:`；不要改成「非白名单就 openExternal」，`file:`、`smb:`、自定义 scheme 都不能交给系统执行。
- Electron Fuses 关闭 `runAsNode`、`NODE_OPTIONS`、`--inspect`，并开启 `onlyLoadAppFromAsar` + `enableEmbeddedAsarIntegrityValidation`；asar 被篡改会启动失败。`enableCookieEncryption` 是单向迁移，刻意未开。
- 渲染进程崩溃按 60 秒滑动窗口计数，超过 3 次停止重试并显示离线页；不要在 `did-finish-load` 里重置计数器。
- 未签名是已知风险：没有 Developer ID + 公证，Squirrel.Mac 的更新安装和 TCC 授权稳定性都受影响。彻底修复需要签名与公证，否则只能把更新降级为「提示 + 打开 Release 页」。

## 项目结构

| 路径 | 内容 |
| --- | --- |
| `main.js` | 主进程：窗口、托盘、权限、更新、离线页、下载、Dock 徽标、窗口状态 |
| `lib/security.js` | URL / 权限判定纯函数 |
| `preload.js` | 预加载脚本，当前为空，保留 contextBridge 扩展位 |
| `offline.html` | 本地离线页，重试目标写死在页面内 |
| `package.json` | npm scripts 与 electron-builder 配置 |
| `build/entitlements.mac.plist` | hardened runtime entitlement；未签名时实际不生效 |
| `scripts/` | 图标生成、语法 / 权限断言、离线页冒烟、fuses 与启动校验 |
| `.github/workflows/` | push / PR 验证与 tag 发布 |
| `assets/icon-source.png` | App 图标源文件，取自 oopz.cn 站点 favicon |
| `assets/icon.png`, `assets/icon.icns`, `assets/icon.iconset/` | 由源文件生成的 macOS 图标 |
| `assets/trayTemplate*.png` | 菜单栏模板图标，保持 O 环 |
| `assets/readme-hero.jpg` | 本页界面截图 |

窗口状态文件位于 `~/Library/Application Support/Oopz/window-state.json`，删除后可恢复默认窗口大小与位置。

## 自定义图标

App 图标与 [oopz.cn](https://oopz.cn/) 站点 favicon 同款，源文件 `assets/icon-source.png` 为 `https://staticcdn.oopz.cn/images/logo2.png`（108×108）。托盘图标保持原有 O 环，不随 App 图标更换——小尺寸下字标不可辨。

替换 `assets/icon-source.png` 后运行：

```sh
python3 scripts/gen_icons.py
```

脚本只依赖 macOS 自带的 `sips` 与 `iconutil`，重新生成 `icon.png`（512×512）、整套 `icon.iconset/` 和 `icon.icns`。

## 故障排查

- **Gatekeeper 拦截**：见上文「macOS 安全提示」；未签名应用没有「任何来源」以外的绕过方式，右键打开即可。
- **更新后版本没变**：Squirrel.Mac 因签名不匹配拒绝安装，去 Releases 手动覆盖。
- **麦克风 / 共享反复弹窗**：TCC 按 cdhash 记录，重新构建会换 cdhash；在系统设置里删除旧授权后重新允许。
- **断网页面循环跳转**：不要给 `offline.html` 加 `window.online` 自动重连；`navigator.onLine` 是弱指示，会误触发并和 `did-fail-load` 形成死循环。
- **本地 `npm run build` 启动日志出现 `app-update.yml` ENOENT**：`--mac dir` 不生成更新元数据，不影响启动；只有 release 流水线产出 `latest-mac.yml`。
- **窗口跑出屏幕**：删除 `~/Library/Application Support/Oopz/window-state.json`，下次启动会重置到默认位置。

## 参与贡献

Issues 与 PR 欢迎。大改动先开 issue 讨论方案；提交前运行：

```sh
npm run check
npm run test:smoke
```

涉及 `main.js` 时再跑 `npm run build` 与 `npm run test:fuses` / `npm run test:boot`，但只在改动完成并确认后执行。

## 许可证

MIT，见 [LICENSE](LICENSE)。
