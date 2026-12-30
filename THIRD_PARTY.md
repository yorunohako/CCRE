# 第三方组件与示例素材

## 显影与视频

- CCRE 通过单独的进程调用 [FFmpeg](https://ffmpeg.org/download.html) 读取视频。使用者需要自行提供 Windows 版 `ffmpeg.exe`。
- 照片联动依赖另行安装的 [darktable](https://www.darktable.org/) 5.8.0 Windows x64。桥接程序及 Lua 脚本按 GPL-3.0-or-later 提供。源码目录为 `bridge/`，其中 `COPYING.txt` 收录 GNU GPL 第三版。安装包中另附该目录和构建脚本。
- 界面使用 Microsoft Edge WebView2。运行时由系统提供或[单独安装](https://developer.microsoft.com/microsoft-edge/webview2/)。Rust 绑定通过 [webview2-rs](https://github.com/wravery/webview2-rs) 提供，包含对 Microsoft WebView2 Loader 的调用。相关资料见 [WebView2 SDK](https://www.nuget.org/packages/Microsoft.Web.WebView2/)。

## 构建依赖

- [Rust 依赖索引与许可文本](licenses/DEPENDENCIES.txt)列出 Windows x64 构建所用的直接和间接依赖，包含构建工具及过程宏。每一项都注明版本、源码包链接和对应的许可文本编号。可在相应版本页下载未修改的上游源码。
- [Rust 标准库版权信息](licenses/RUST-STANDARD-LIBRARY.html)随构建所用的 Rust 1.99.1 工具链提供。
- 核心代码和桥接代码在本项目中分别标识。上述第三方许可适用于对应的组件。

## 文档与样片

- 论文 PDF 中的公式使用 [KaTeX](https://katex.org/) 0.16.22 排版，附[许可文本](licenses/KATEX.txt)。
- 网页版公式由 [Tectonic](https://github.com/tectonic-typesetting/tectonic/blob/master/LICENSE) 编译 LaTeX 源稿，再用 [PyMuPDF](https://pymupdf.readthedocs.io/en/latest/about.html#license-and-copyright) 导出为 SVG。Tectonic 采用 MIT 许可，各依赖适用其自身条款。PyMuPDF 提供 AGPL 和商业许可。两者仅在制作文档时使用。
- 论文中的海岸示例和手册中的演示照片取自 [RevelRAW Sample RAW Files](https://github.com/tellodaniel/revelraw-sample-raw-files) 的 CC0 素材。手册中的文件名用于演示。
- 本项目与 darktable、FFmpeg 和 Microsoft 没有隶属关系。
