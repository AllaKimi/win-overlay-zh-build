# Windows 覆盖层中文本地化云构建

个人、非官方的构建配方：把 [suckbus/vodka-zh](https://github.com/suckbus/vodka-zh) v0.9.2 的简体中文覆盖层翻译移植到 [ClemEsBot1/vodka-continued](https://git.gtahub.st/ClemEsBot1/vodka-continued) 的正式版 **1.1.3**，在 GitHub Actions 的 `windows-2025` 运行器上编译。

- `overlay/` 只放相对官方 1.1.3 源码改动或新增的 46 个文件（45 个 Rust 源文件 + `crates/larp-overlay/assets/NotoSansSC.ttf`）。
- `.github/workflows/build.yml` 运行时下载官方 1.1.3 源码归档并核对 SHA-256，覆盖 `overlay/`，再执行官方 `scripts/fetch-ffx.ps1` 和 `cargo build --release --locked -p larp --target x86_64-pc-windows-msvc`。
- 产物是单个 `overlay-runtime.exe`（部署时改回运行器要求的文件名）和它的 `SHA256SUMS.txt`，上传为 Actions artifact；不改启动器、不改更新源、不发布 Release。
- 构建标记设为官方 1.1.3 的 `b2676aa62d76-20261227191950`，让已安装的启动器把自定义内核认作同一构建。

许可：上游 Vodka Continued 为 GPL-3.0-or-later；vodka-zh 汉化为 GPL-3.0-or-later；内嵌 Noto Sans SC 子集为 SIL OFL 1.1。此仓库不包含游戏文件。
