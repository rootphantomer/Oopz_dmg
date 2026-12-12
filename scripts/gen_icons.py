"""
从 assets/icon-source.png 生成 Oopz App 图标资源（仅依赖 macOS 自带的 sips / iconutil）。

源文件来自 oopz.cn 的站点图标：https://staticcdn.oopz.cn/images/logo2.png

输出：
  - assets/icon.png          512x512 主图标
  - assets/icon.iconset/     icns 中间产物（保留便于核对）
  - assets/icon.icns         macOS 应用图标

托盘图标 assets/trayTemplate*.png 保持原样：小尺寸下字标不可辨，仍用 O 环。
"""

import os
import subprocess

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSETS = os.path.join(ROOT, "assets")
SOURCE = os.path.join(ASSETS, "icon-source.png")
ICONSET = os.path.join(ASSETS, "icon.iconset")

# iconset 要求的文件名 -> 像素尺寸
ICONSET_SIZES = [
    ("icon_16x16.png", 16),
    ("icon_16x16@2x.png", 32),
    ("icon_32x32.png", 32),
    ("icon_32x32@2x.png", 64),
    ("icon_128x128.png", 128),
    ("icon_128x128@2x.png", 256),
    ("icon_256x256.png", 256),
    ("icon_256x256@2x.png", 512),
    ("icon_512x512.png", 512),
    ("icon_512x512@2x.png", 1024),
]


def resize(size: int, destination: str) -> None:
    subprocess.run(
        ["sips", "-z", str(size), str(size), SOURCE, "--out", destination],
        check=True,
        stdout=subprocess.DEVNULL,
    )


def main() -> None:
    if not os.path.isfile(SOURCE):
        raise SystemExit(f"缺少图标源文件：{SOURCE}")

    os.makedirs(ICONSET, exist_ok=True)
    for name, size in ICONSET_SIZES:
        resize(size, os.path.join(ICONSET, name))

    resize(512, os.path.join(ASSETS, "icon.png"))
    subprocess.run(
        ["iconutil", "-c", "icns", ICONSET, "-o", os.path.join(ASSETS, "icon.icns")],
        check=True,
    )
    print("✓ icon.png (512x512)")
    print("✓ icon.iconset + icon.icns")
    print("托盘图标保持不变（assets/trayTemplate*.png）")


if __name__ == "__main__":
    main()
