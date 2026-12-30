<h1 align="center">Cinematic Color Reverse Engine</h1>

<p align="center"><strong>电影色彩逆向引擎（CCRE）</strong>　·　从影片提取配色，为 RAW 照片生成可编辑的 darktable 配方</p>
<p align="center">
  <strong><a href="https://github.com/yorunohako/CCRE/releases/latest/download/CCRE-0.1.0-Windows-x64.zip">下载 Windows x64 版</a></strong>　·　<a href="#start-here">安装</a>　·　<a href="#manual-index">使用手册</a>　·　<a href="#coast">三档实拍对照</a>　·　<a href="#methods">算法论文</a>　·　<a href="#build">源码构建</a>
</p>

<p align="center"><a href="docs/manual/photo.png"><img src="docs/manual/photo.png" width="100%" alt="CCRE 照片页。中央是海岸照片预览，下方是影片的色调组与代表帧，右侧可以切换档位和调整色轮"></a></p>

## 项目介绍

**CCRE 是一款在 Windows 本机运行的电影配色分析与照片调色工具。** 它从影片中提取不同亮度下的颜色，生成可以在 darktable 里继续编辑的配方。你可以用整部电影作为参考，也可以只取一段窗边的暖光，或挑出散落在不同镜头里的冷色夜景。

例如，你想保留海面的冷蓝，又想让前景的草地带一点夕阳的暖色。先在影片里选出接近的光线，再用同一张照片对照原编辑和三档结果。如果海面的蓝色已经合适，草地却太黄，可以单独调高光色轮，或减小配方的混合比例。

- **按镜头选色。** 在全片、选区和相似色调组之间切换，查看代表帧、主色与明暗分布。停留在照片页点选其他色调组，当前照片会直接换用对应配方。
- **从低、中、高三档起步。** CCRE 将画面分为七个明度区间，分别统计近中性区域的偏色和场景颜色。每档独立计算阴影、高光、全局彩度与对比度，换档时色相也可能变化。
- **对照原编辑再决定。** 拖动分界线，检查高光、暗部和肤色。换一张照片后，可试用“按照片调整 · Beta”，让程序依据实际显影结果修正配方。
- **保留可编辑的结果。** 在 darktable 中创建新版本，或将配方导出为 `.dtstyle`。还可以保存工程、导出分析数据，在符合条件时生成 3D LUT。最终照片由 darktable 导出。

影片分析和照片试色均在本机完成，无需上传素材或调用大模型。场景中的灯光、布景和后期调色会共同影响取色结果。是否保留某种偏色，仍由摄影者判断。

<a name="start-here"></a>

## 开始使用

1. **解压程序。** 下载 [CCRE 0.1.0 Windows x64](https://github.com/yorunohako/CCRE/releases/latest)，完整解压到可写文件夹。系统需安装 [Microsoft Edge WebView2 运行时](https://developer.microsoft.com/microsoft-edge/webview2/)。
2. **准备视频解码器。** 从 [FFmpeg 下载页](https://ffmpeg.org/download.html) 获取 Windows 版本，将 `ffmpeg.exe` 放在 `CCRE.exe` 旁。也可以将 `CCRE_FFMPEG` 设为该文件的绝对路径。程序优先使用同目录文件。
3. **分析影片。** 启动 CCRE，拖入视频。第一次建议选一段短镜头，点“分析选区”，在“色调与代表帧”里挑选参考。只分析影片时，到这里就可以查看结果。
4. **试用照片。** 另装支持 Lua 和 MCP 的 [darktable 5.8.0 Windows x64](https://www.darktable.org/install/)。保存并退出已打开的 darktable，在 CCRE 中按 <kbd>F</kbd>，选择“启动 darktable 并连接”。在暗房打开照片，回到 CCRE 选择色调和档位。

<details>
<summary>darktable 装在自定义目录时如何连接</summary>

把 `CCRE_DARKTABLE_BIN` 设为 darktable 的 `bin` 子目录绝对路径。该目录应包含 `darktable.exe`、`darktable-mcp.exe`、`libdarktable.dll` 和 `lua54.dll`。

</details>

> **保存与分享**　试色使用临时工作副本。创建暗房版本时，darktable 会向图库写入新版本，并可能更新 XMP 旁车文件。公开工程或分析记录前，请检查其中的素材名称、路径和画面信息。

<a name="manual-index"></a>
<a name="manual-compare"></a>

## CCRE 使用手册

[阅读图文手册](docs/handbook.md)　·　[下载手册 PDF（15 页）](docs/CCRE-使用手册.pdf)

第一次试色可以按顺序阅读 [影片取色](docs/handbook.md#manual-read)、[暗房连接](docs/handbook.md#manual-connect)、[三档对照](docs/handbook.md#manual-compare) 和 [保留修改版](docs/handbook.md#manual-apply)。已经在使用 CCRE 的读者可直接查阅 [快捷键](docs/handbook.md#manual-keys) 或 [常见问题](docs/handbook.md#manual-help)。

<details>
<summary><strong>在本页展开完整图文手册</strong></summary>

### 操作目录

第一次使用，按第 3 至 8 页走一遍，再到第 11 页保存照片。已经有调色结果时，直接点下方条目跳转。

- 03　[第一次启动](#manual-start)　准备软件、影片和一张照片
- 04　[认识工作区](#manual-workspace)　认清监视器、时间轴和颜色面板
- 05　[从影片提取配色](#manual-read)　核对输入、分析全片或单个镜头
- 06　[连接 darktable，打开照片](#manual-connect)　让 CCRE 跟随当前暗房照片
- 07　[三档风格怎么选](#manual-comparison)　在同一张照片上看低、中、高三档
- 08　[拖动拉帘，比较原版和修改版](#manual-wipe)　一个按钮切换左右、上下与关闭
- 09　[把配方调到合适的程度](#manual-tune)　控制混合、色轮和照片影调
- 10　[同一套颜色，换照片后怎么办](#manual-adapt)　区分按照片调整与按照片试配
- 11　[保留修改版，导出照片](#manual-apply)　保留原版，在暗房导出成片
- 12　[下次继续，或把配方用到别处](#manual-export)　工程、样式、LUT 和分析数据
- 13　[保存两套配方，来回比较](#manual-clips)　把不同镜头的配方存在工程里
- 14　[遇到问题时先检查这里](#manual-help)　按钮变灰、连接和缓存问题
- 15　[快捷键速查](#manual-keys)　常用键盘操作与示例说明

> <strong>先分清两种画面</strong>　电影页显示取色用的源画面。切到 darktable 页，才能在照片上查看修改。按 <kbd>F</kbd> 可以在这两个页面之间切换。

<a name="manual-start"></a>

### 03　第一次启动

> **下载版说明**　公开安装包提供 CCRE 和暗房桥接文件。请从 [FFmpeg 下载页](https://ffmpeg.org/download.html) 获取 Windows 版本，将解压后的 `ffmpeg.exe` 放到 `CCRE.exe` 旁边。

准备一段能在本机读取的视频，再选一张有明暗层次的照片。先用短片走通流程，熟悉之后再分析长片。

<p align="center"><img src="docs/manual/scene0.jpg" alt="海岸" width="23%"> <img src="docs/manual/scene1.jpg" alt="花田" width="23%"> <img src="docs/manual/scene2.jpg" alt="落日" width="23%"> <img src="docs/manual/scene3.jpg" alt="雪林" width="23%"></p>

本书用四幅公开样片组成 24 秒演示短片，每个画面持续 6 秒。练习时可换成自己的素材。

#### 1　把程序完整解压到可写的文件夹

将解压得到的四个程序和桥接文件与单独下载的 `ffmpeg.exe` 放在同一层。程序会在旁边创建数据目录。保留随包说明和许可文件。界面需要 Microsoft Edge WebView2 运行时。

<code>CCRE.exe　ffmpeg.exe　ccre-preview.exe　ccre-snapshot.dll　ccre.lua</code>

#### 2　准备 darktable

只分析影片可直接启动 CCRE。照片联动需要另装 <strong>darktable 5.8.0 Windows x64</strong>，建议用默认安装位置并确认包含 Lua 和 MCP 组件。若已单独打开暗房，请先保存工作并正常退出，到第 6 页再由 CCRE 启动。

#### 3　打开程序，拖入影片

双击 <code>CCRE.exe</code>，将视频拖进左下方的项目面板。也可以点右上角的<strong>导入影片</strong>，或按 <kbd>Ctrl + I</kbd> 选择文件。

#### 4　检查画面

左下方应出现素材缩略图，上方监视器显示电影，底部可以拖动播放头。若右侧提示色彩标签不完整，先到[第 5 页](#manual-read)核对输入。

> <strong>本地处理</strong>　影片只用于读取画面，程序不处理音轨。试色使用暗房工作副本。点击创建版本前，CCRE 的临时调整不会写进原编辑。

<a name="manual-workspace"></a>

### 04　认识工作区

先看上方画面，在下方确定要分析的时间范围，再用右侧面板取色。右下角的蓝色按钮会随分析范围改变名称。

<p align="center"><a href="docs/manual/workspace.png"><img src="docs/manual/workspace.png" width="850" alt="打开短片后的工作区，监视器在上，项目和取样范围在下，右侧为 CCRE 颜色"></a></p>

<p align="center">图 1　影片已经载入，尚未分析。此时“低、中、高”呈灰色，先点右下角的“分析全片”。</p>

1. **监视器**　点上方标签，在电影、固定帧和暗房照片之间切换。
2. **项目**　单击缩略图选择影片。点“选段”找回保存的片段。
3. **取样范围**　拖动播放头找画面。分析后可在“色调与代表帧”里挑场景。
4. **CCRE 颜色**　从上往下确认输入、取样和风格。向下滚动可找到照片影调。

> <strong>找不到某个面板</strong>　打开顶部的“视图”，点“重置布局”。再次用快捷键找镜头前，先点一下电影画面或时间轴，让光标离开输入框。

<a name="manual-read"></a>

### 05　从影片提取配色

先决定这次想要整部影片的色彩倾向，还是某个镜头的光线。黄昏和夜景差别很大时，分别分析更容易看清各自的特点。

#### 先核对输入色彩

有可靠标签时沿用自动识别。标签不完整时，按片源资料确认色彩空间与信号范围。示例短片按 SDR、Rec.709、限幅制作，已知这些信息才手动选用图中设置。

<p align="center"><img src="docs/manual/input.png" alt="输入色彩，手动指定 SDR Rec.709、限幅和仅 CPU" width="305"></p>

<p align="center">图 2　示例短片的输入设置</p>

#### 1　取整部影片的颜色

展开<strong>取样设置</strong>，分析范围选<strong>整部影片</strong>，采样方式选<strong>等时分组 · 每组 4 帧</strong>。长片先试默认的 60 秒间隔上限。点<strong>分析全片</strong>，等底部出现分析完成的提示。

#### 2　只取一个镜头时，改用选区

将播放头放到想要的画面，按 <kbd>X</kbd> 搜索前后硬切。逐帧核对边界，必要时用 <kbd>I</kbd> 标记首帧、<kbd>O</kbd> 标记尾帧。选<strong>入点至出点</strong>，点<strong>分析选区</strong>。两个标记所在的帧都包括在内。

#### 3　挑选参考，先试中档

在<strong>电影风格化</strong>下拉框中选整段，或者选择分析得到的某组相似画面，点<strong>中</strong>。按 <kbd>F</kbd> 到照片页查看效果。改变输入、时间范围或取样框后，重新分析再选档。

#### 读懂取样结果

本例把间隔上限设为 2 秒。24 秒短片分成 12 个时间组，每组取 4 帧，共 48 帧。各时间组等权。过亮、过暗或明暗变化不足的画面可能不参与风格计算。

> <strong>同一张缩略图，两种用法</strong>　打开“色调与代表帧”，找到“相似色调”。在电影页点缩略图可定位镜头，按 <kbd>X</kbd> 复核边界。在 darktable 照片页点缩略图或名称，当前照片就会换上这组电影风格，右侧下拉框同步选中。首次未选档时使用中档。

<a name="manual-connect"></a>

### 06　连接 darktable，打开照片

按 <kbd>F</kbd> 或点监视器上方的 <strong>darktable</strong>。第一次切换到照片页时，画面中央有一个启动按钮。

<p align="center"><a href="docs/manual/link.png"><img src="docs/manual/link.png" width="850" alt="尚未连接的照片页，启动 darktable 并连接按钮在画面中央"></a></p>

<p align="center">图 3　初次连接。下方的对比和创建版本按钮要等照片载入后才能使用。</p>

#### 1　在 CCRE 里启动暗房

点<strong>启动 darktable 并连接</strong>。若遇到已在运行的提示，先在原来的 darktable 中保存并正常退出，再回来重试。

#### 2　在 darktable 中打开照片

若还没入库，用 darktable 的导入功能添加照片。双击图库缩略图进入暗房，先校正曝光和白平衡。CCRE 的“原编辑”就是这时的画面，包含已有调整。

#### 3　切回 CCRE，等清晰预览

看到照片名和图像尺寸后，核对是不是刚打开的照片。拖动参数时会先显示快速预览，松手后再生成清晰图。换图时也要等这一步完成。

> <strong>只想返回电影</strong>　再按 <kbd>F</kbd> 即可。点“断开”会结束照片联动，darktable 窗口仍然保留。要重新连接，请先正常退出独立运行的 darktable。

<a name="manual-comparison"></a>

### 07　三档风格怎么选

先看左上角的原编辑，再比较草丛的暖色、天空的蓝和小路的暗部。以下四幅图来自同一张照片、同一段分析，混合均为 100%，未使用按照片调整。

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/figures/coast-dark.png">
    <img src="docs/figures/coast.png" width="850" alt="海岸照片的四幅等尺寸预览。左上为原编辑，右上为低档，左下为中档，右下为高档。随档位升高，受光草地逐渐转暖，远处海面仍偏冷">
  </picture>
</p>

<p align="center">查看单张原图　<a href="docs/manual/base.png">原编辑</a>　·　<a href="docs/manual/grade0.png">低档</a>　·　<a href="docs/manual/grade1.png">中档</a>　·　<a href="docs/manual/grade2.png">高档</a></p>

- **原编辑**　当前暗房里的照片。比较时先记住云的亮度和沙地的颜色。
- **低档**　偏重多次出现的轻微偏色。想保留现场的冷暖关系，可从这里开始。
- **中档**　兼顾光线和场景色。这张图里，草地略暖，远处海面仍偏冷。
- **高档**　更多采用场景颜色。看近处金色的草和阴影，判断是否偏暖。

#### 为什么换档后色相也会变

CCRE 将取样画面分成七个明度区间，分别统计接近灰色的区域和场景颜色。每档独立计算阴影、高光的色相和强度，再根据影片的彩度、色相分布和明暗跨度调整照片影调。

> <strong>固定档位，比较不同色调</strong>　在照片页用“电影风格化”下拉框换组，下方缩略图同步高亮。档位、混合比例、拉帘和缩放保持不变。按 <kbd>Ctrl + Z</kbd> 撤销。

<a name="manual-wipe"></a>

### 08　拖动拉帘，比较原版和修改版

<p align="center"><a href="docs/manual/tools.png"><img src="docs/manual/tools.png" width="850" alt="照片工具栏，从左往右依次是电影、原编辑、拉帘对比"></a></p>

照片清晰后，点“原编辑”右侧的<strong>拉帘对比</strong>。<br>每次都点同一个位置，按钮名称会改变。

#### 第一次点　左右对比

左边是原编辑，右边是临时配方。

<p align="center"><a href="docs/manual/left.png"><img src="docs/manual/left.png" width="850" alt="竖直分界线居中，按住中间手柄向左或向右拖动"></a></p>

#### 第二次点　上下对比

上方是原编辑，下方是临时配方。

<p align="center"><a href="docs/manual/top.png"><img src="docs/manual/top.png" width="850" alt="水平分界线居中，按住中间手柄向上或向下拖动"></a></p>

#### 第三次点　关闭拉帘

回到整张修改版。拖动只影响查看，不会改变配方。要创建暗房版本，先关闭拉帘并等清晰预览完成。更换照片或修改暗房历史也会结束对比。

> <strong>精细移动</strong>　按住中间手柄拖动，双击回到中央。选中手柄后，用对应方向键移动 1%，按住 <kbd>Shift</kbd> 移动 10%。<kbd>Home</kbd> 显示完整配方，<kbd>End</kbd> 显示完整原编辑。

<a name="manual-tune"></a>

### 09　把配方调到合适的程度

整体效果太浓，先降低混合。只有暗部或亮部偏色，再动对应的色轮。

#### 先减少混合

找到两个色轮下方的<strong>混合</strong>。试着从 100% 拉到 50%，看肤色、白墙、云层有没有变得自然。0% 显示原编辑，双击滑块回到 100%。

下拉框中的<strong>强度</strong>按比例缩小色轮、彩度和对比度参数。<strong>混合</strong>控制整层的不透明度，两者在高饱和区域的观感可能不同。

#### 再判断问题出在哪一端

点“阴影”旁的眼睛暂时关闭这一端。若暗处的偏色消失，重新打开，把阴影色轮上的点向圆心移。高光也可以同样检查。

绕圆心转动会改变色相，离圆心越远作用越强。双击圆盘重置该端。点眼睛只切换开关，保留数值。

#### 最后看明暗和彩度

展开<strong>照片影调</strong>。全局彩度控制颜色的浓淡，对比度改变明暗之间的差别。每次动一项，松手等画面清晰，再用拉帘比较。

想退回上一步，按 <kbd>Ctrl + Z</kbd>。要清空整套临时调整，点混合滑块右侧的复位按钮。

<p align="center"><img src="docs/manual/palette.png" alt="CCRE 颜色面板，已选整部影片和中档，阴影与高光色轮下面是混合滑块" width="305"></p>

<p align="center">图 4　右侧颜色面板。档位下面的色条从左到右显示中性灰从暗到亮的预计偏色。</p>

> <strong>人像怎么检查</strong>　让分界线经过面部与背景，观察亮面和暗面。若背景舒服但脸偏黄，先降低混合，再单独检查高光。局部肤色仍需在暗房里判断。

<a name="manual-adapt"></a>

### 10　同一套颜色，换照片后怎么办

照片里已有的光色会影响结果。例如，暖色配方叠在落日人像上可能显得过黄。先看原编辑，再决定是换参考、降低混合，还是让程序重新试算。

<p align="center"><img src="docs/manual/adjust.png" alt="按照片调整后的面板，对照原编辑、原档和调整后的彩度与明暗跨度" width="305"></p>

<p align="center">图 5　海岸照片的试配结果。可在面板中查看前后数值。</p>

#### 按照片调整 · Beta

在<strong>电影风格化</strong>里选档，连接照片，等清晰预览出现。点<strong>按照片调整 · Beta</strong>。程序会测量原有偏色，试调色轮、彩度和对比度，再用暗房预览复核。

找不到合适的候选就保留原档。测量时可点“取消试配”。采纳后按 <kbd>Ctrl + Z</kbd> 可以撤销。

#### 读懂这次结果

<p align="center"><img src="docs/figures/adapt.svg" width="540" alt="按照片调整示例。原编辑的彩度和明暗跨度为 0.033、0.463，原档为 0.037、0.443，调整后为 0.040、0.443。"></p>

这次颜色稍浓，明暗跨度在显示精度内没变。跨度指明度第 95 与第 5 百分位之差，反映画面里较亮与较暗区域相隔多远。

#### 只想调整浓淡和反差

在<strong>照片影调</strong>里选择目标，点<strong>按照片试配</strong>。它保留当前色轮，尝试改变全局彩度与对比度。适合已经喜欢现有冷暖关系的照片。

> <strong>最后用眼睛决定</strong>　数值衡量画面分布，程序不会识别人脸或衣物。荧光衣服、霓虹灯等局部颜色需要单独检查。试配不会自动创建版本。

<a name="manual-apply"></a>

### 11　保留修改版，导出照片

先在 CCRE 创建暗房版本，再回到 darktable 导出照片。原编辑会保留。

<p align="center"><a href="docs/manual/photo.png"><img src="docs/manual/photo.png" width="850" alt="照片已连接，照片下方一行的最右端是蓝色的创建暗房版本按钮"></a></p>

<p align="center">图 6　核对左下角的照片名称。关闭拉帘，退出“原编辑”，再点照片下方右侧的“创建暗房版本”。</p>

<p align="center"><a href="docs/manual/version.png"><img src="docs/manual/version.png" width="460" alt="创建新的暗房版本确认框，显示当前照片、色轮、彩度、对比度和混合比例"></a></p>

#### 核对后再确认

检查照片名和混合比例，点<strong>创建版本</strong>。原版本保留。darktable 会同步编辑到图库，并可能按设置更新 XMP 旁车文件。相机原文件保持不变。

#### 要得到 JPEG 照片

回到 darktable，在图库中选择刚创建的新版本，打开导出面板。选好输出文件夹、文件名和 JPEG 格式，再执行导出。打开生成的照片，放大检查高光、暗部和肤色。

<a name="manual-export"></a>

### 12　下次继续，或把配方用到别处

保留影片和取样设置用<strong>保存工程</strong>。想给另一张照片用同一套颜色，导出 darktable 样式。要生成可看的图片，请看[第 11 页](#manual-apply)。

<p align="center"><a href="docs/manual/export.png"><img src="docs/manual/export.png" width="460" alt="CCRE 导出对话框，提供 darktable 样式、3D LUT、完整分析记录和逐帧数据"></a></p>

<p align="center">图 7　导出配方。此例含照片影调，3D LUT 选项不可用。</p>

#### 保留工程　<code>.ccre</code>

按 <kbd>Ctrl + S</kbd> 保存素材路径、选段、标记、取样设置与配方。下次按 <kbd>Ctrl + O</kbd> 打开，按需重新分析。移动影片前先记住原位置。

#### 复用样式　<code>.dtstyle</code>

按 <kbd>Ctrl + M</kbd>，选择<strong>darktable 样式</strong>，输入名称，点<strong>另存为</strong>。在 darktable 中导入样式并应用到另一张照片，检查白平衡和模块顺序。

#### 其他导出格式

- <code>.cube</code>　17³ 的 sRGB 近似转换。先让全局彩度和对比度都为零，图层不透明度为 100%。需要完整保留影调和混合时，请用样式。
- <code>.json</code>　保存分析记录、分组统计和当前配方，适合复核取样和参数。
- <code>.csv</code>　保存逐帧时间戳和测量数据，便于在表格里检查取样结果。

> <strong>分享前检查</strong>　工程和 JSON 可能包含本机路径，导出文件名可能带有素材名。对外发布前检查内容、文件名和图片元数据。导出起始目录为程序旁的 <code>Exports</code>。

<a name="manual-clips"></a>

### 13　保存两套配方，来回比较

同一部影片有时既有夕阳，也有冷光雪景。把两个镜头分别存为选段，就能在同一张照片上比较，不需要凭记忆调回上一组参数。

<p align="center"><a href="docs/manual/scene2.jpg"><img src="docs/manual/scene2.jpg" width="590" alt="演示短片中的暖色落日"></a></p>

<p align="center">选段 A　落日，演示短片第 12 至 18 秒</p>

<p align="center"><a href="docs/manual/scene3.jpg"><img src="docs/manual/scene3.jpg" width="590" alt="演示短片中的林间雪景"></a></p>

<p align="center">选段 B　雪林，演示短片第 18 至 24 秒</p>

#### 1　保存第一个选段

在电影页用 <kbd>I</kbd> 和 <kbd>O</kbd> 选好镜头。知道时间时也可按 <kbd>Ctrl + G</kbd>，输入起点和结束边界，例如 12 和 18 秒。结束边界上的画面留给下一段。按 <kbd>Ctrl + Enter</kbd> 保存，双击选段名称改名。

#### 2　把当前效果存到这一段

在“取样设置”中选<strong>入点至出点</strong>，点<strong>分析选区</strong>，选档并调好混合。确认左下“选段”面板只选中了这一段，点颜色面板的<strong>存入选段</strong>。缩略图左上角会出现“配方”。

#### 3　用第二段重复，再切到照片

另选一个镜头，保存为新选段，分析并存入另一套配方。按 <kbd>F</kbd> 显示照片，轮流点两张缩略图左上角的<strong>配方</strong>，等预览更新。选中片段本身不会替换配方。

> <strong>关闭前保存工程</strong>　按 <kbd>Ctrl + S</kbd> 保留这两套选段配方。调出配方时，当前照片和播放头的位置保持不变。拉帘比较的左侧或上方始终是暗房原编辑。

<a name="manual-help"></a>

### 14　遇到问题时先检查这里

先看窗口底部的状态提示，再对照下面的现象逐项排查。

<details>
<summary><strong>视频打不开或解码报错</strong></summary>

确认素材在本机可读，<code>ffmpeg.exe</code> 在程序旁。展开“输入色彩”，把视频解码改成“仅 CPU”再试。

</details>

<details>
<summary><strong>低、中、高不能点</strong></summary>

确认已经分析。若范围、输入或取样框变过，重新分析。单帧过暗或明暗变化很小时，扩大选区再试。

</details>

<details>
<summary><strong>选档后看不到变化</strong></summary>

按 <kbd>F</kbd> 切到照片，核对暗房里打开的图。退出“原编辑”，检查混合是否为 0%，等清晰预览完成。

</details>

<details>
<summary><strong>照片一直未连接</strong></summary>

保存并退出已打开的暗房，回到 CCRE 点“启动 darktable 并连接”。检查版本，然后在暗房打开照片。

</details>

<details>
<summary><strong>拉帘没有出现</strong></summary>

在照片页选一套有效配方，等待清晰图。切换预览尺寸后，两张图要重新对齐。换图或修改历史后请重新点“拉帘对比”。

</details>

<details>
<summary><strong>无法创建版本</strong></summary>

关闭拉帘和“原编辑”，确认临时调整有效、混合大于零。若刚在暗房修改过编辑，等新历史同步后再确认。

</details>

<details>
<summary><strong>显示时间组过多</strong></summary>

加大间隔上限或缩短范围。等时分组单次最多 720 组。想查一个镜头，用 <kbd>X</kbd> 定位后只分析选区。

</details>

#### 退出时会清理什么

正常退出会释放暗房工作副本。同一目录下最后一个 CCRE 实例退出时会清理显影内核缓存，等内置浏览器关闭后再清理网页和图形缓存。占用中的文件留到下次正常退出时重试。

工程、导出、照片、图库和面板布局都会保留。下次首次显影可能稍慢。

> <strong>无需手动清空数据目录</strong>　里面还有界面设置。关闭 CCRE 不会强制关闭 darktable。若取消退出，当前工作可以继续。

<a name="manual-keys"></a>

### 15　快捷键速查

按键作用取决于当前面板。要逐帧移动，先点时间轴。要精细移动拉帘，先点分界线中央的手柄。

#### 文件与画面

- <kbd>Ctrl + I</kbd>　/　<kbd>Ctrl + O</kbd>　导入影片，打开工程
- <kbd>Ctrl + S</kbd>　/　<kbd>Ctrl + M</kbd>　保存工程，导出配方或分析数据
- <kbd>F</kbd>　/　<kbd>F1</kbd>　切换照片与电影，打开软件内帮助
- <kbd>Ctrl + Z</kbd>　/　<kbd>Ctrl + Shift + Z</kbd>　撤销、重做 CCRE 中的操作

#### 播放与取样

- <kbd>空格</kbd>　/　<kbd>J　K　L</kbd>　播放或暂停，倒放、停止、正放
- <kbd>左、右方向键</kbd>　前后逐帧查看，按住 Shift 一次移动 5 帧
- <kbd>X</kbd>　/　<kbd>Esc</kbd>　查找当前镜头，取消搜索或退出工具
- <kbd>I</kbd>　/　<kbd>O</kbd>　设置入点、出点，包含两个边界上的画面
- <kbd>Ctrl + G</kbd>　/　<kbd>Ctrl + Enter</kbd>　输入精确时段，保存选段。输入时段不含结束边界
- <kbd>R</kbd>　/　<kbd>D</kbd>　框选取样区，读取像素颜色
- <kbd>P</kbd>　/　<kbd>Q</kbd>　固定参考，在原画与固定参考之间切换

#### 选中拉帘手柄后

- <kbd>方向键</kbd>　/　<kbd>Shift + 方向键</kbd>　沿当前方向移动分界线，每步 1% 或 10%
- <kbd>Home</kbd>　/　<kbd>End</kbd>　整张显示临时配方，整张显示原编辑
- <kbd>双击分界线</kbd>　将分界线恢复到画面中央

> <strong>版本与示例</strong>　CCRE 0.1.0 · Windows x64 · darktable 5.8.0。书中照片来自 RevelRAW 公开样片集的 CC0 素材，短片由四张样片生成。界面图以演示工程实拍，文件名仅作示范。预览采用 sRGB，最终照片请在暗房中核对。

</details>

<a name="methods"></a>

## 基于明度分区的电影色彩迁移

<p align="center"><strong>三档风格化与 RAW 照片适配</strong></p>
<p align="center">Cinematic Color Reverse Engine（CCRE，电影色彩逆向引擎）　·　0.1.0　·　2026 年 12 月</p>
<p align="center"><a href="docs/CCRE-算法与验证.pdf">论文 PDF（10 页）</a>　·　<a href="docs/equations.tex">LaTeX 公式源文件</a>　·　<a href="#paper-contents">目录</a>　·　<a href="#paper-terms">主要术语</a>　·　<a href="#results">实验结果</a>　·　<a href="#coast">样片对照</a>　·　<a href="#reproduce">复算与数据</a></p>

**摘要**　电影画面中，布景的固有色与跨镜头共有的偏色往往交织在一起。若直接迁移画面主色，照片容易偏向场景中某一物体的颜色。CCRE 在七个明度区间内分别估计近中性偏色与场景色，依据跨镜头的颜色一致性求解低、中、高三档 darktable 配方。两种电影配色与六张 RAW 照片组成 12 组配对。三档相对原编辑的平均颜色变化量依次为 1.220、2.172、3.235。在 24 次相邻档对照中，匹配全局彩度参数后，图像间颜色距离的中位数仍为 0.634。按照片显影结果调整配方后，超出预设明暗限制的结果由 3 个减至 0 个，但一组配对中低档的变化量超过了中档。

**关键词**　色彩迁移　·　Oklab　·　正则化最小二乘　·　RAW 显影　·　darktable

<a name="paper-contents"></a>

#### 目录

1. [电影风格化与分色复现](#paper-1)
2. [影片取样与分区测色](#paper-2)
3. [跨镜头的颜色一致性与目标偏色](#paper-3)
4. [三档风格化的参数求解](#paper-4)
5. [依据显影结果调整照片配方](#paper-5)
6. [已知分色的复现实验](#paper-6)
7. [全局彩度无法单独解释档位差异](#paper-7)
8. [海岸照片与双色块的分档对照](#paper-8)
9. [讨论与结论](#paper-9)

<a name="paper-terms"></a>

#### 主要术语

- **色彩迁移**（Color Transfer）　把参考画面的配色特征用于另一幅图像。
- **明度**（Lightness）　Oklab 的 L 分量，决定像素所属的明暗区间。
- **彩度**（Chroma）　颜色在 Oklab 空间中到中性轴的距离。
- **近中性偏色**（Near-Neutral Color Cast）　从接近灰色的像素估计的偏色方向和幅度。
- **色相集中度**（Hue Concentration）　衡量颜色集中在少数色相上的程度。
- **正则化最小二乘**（Regularized Least Squares）　在拟合目标偏色的同时，限制色轮的调节幅度。

<a name="paper-1"></a>

### 1　电影风格化与分色复现

#### 1.1　成片颜色的两种解释

同一面红墙可以让多个镜头呈现相似的暖色。摄影者可能希望将这种暖色保留在照片里，但它也会干扰对后期调色的判断。光源、布景、相机响应和后期处理共同影响画面颜色，仅凭成片通常无法唯一确定调色参数。

经典统计色彩迁移方法匹配参考图与目标图的通道统计量<sup><a href="#ref-1">[1]</a></sup>。电影中的场景随时间变化，阴影和高光的偏色也可能不同。CCRE 按时间组和明度区间估计颜色分布，求出暗房可编辑的参数。计算在本机完成，无需语义识别或大模型。

**处理流程**　影片取样（按时间组汇总） → 区间测色（分开记录两类偏色） → 分档求解（阴影、高光与影调） → 照片验证（实测后接受或保留）

#### 1.2　图像变化量与复现误差

风格化实验检验全局彩度能否单独解释三档之间的差异。分色复现实验则考察估计配方与已知配方的显影结果相差多远。对两幅已对齐的图像 X、Y，取 n 个对应位置在 Oklab 空间<sup><a href="#ref-2">[2]</a></sup> 中的平均欧氏距离，乘以 100，记为 D。

<p align="center"><a name="eq-01"></a><picture><source media="(max-width: 620px)" srcset="docs/figures/narrow/eq-01.svg"><img src="docs/figures/eq-01.svg" alt="式（1）　同位置像素在 Oklab 空间中的平均欧氏距离乘以 100"></picture></p>

> **指标解释**　原编辑指照片在应用配方前的暗房显影结果。以原编辑为参照，D 表示改动幅度。以已知配方的显影结果为参照，D 表示复现误差。两者都不评价照片的美感。

<a name="paper-2"></a>

### 2　影片取样与分区测色

CCRE 按片源色彩标签或用户指定的设置将画面转换到显示空间，并按取样时段分组。若用户选择一组相似色调，统计范围限于该组画面。记至少含一帧有效画面的时间组数为 G。

#### 2.1　显示空间转换与有效帧筛选

对归一化 sRGB 通道 u 先做逆传递<sup><a href="#ref-3">[3]</a></sup>。两个固定矩阵将线性 RGB 映射到 Oklab<sup><a href="#ref-2">[2]</a></sup>，其间逐通道取立方根。L 表示明度，向量 v = (a, b) 表示色彩方向，C 是其长度。矩阵系数见[色彩转换实现](src/color.rs)。

<p align="center"><a name="eq-02"></a><picture><source media="(max-width: 620px)" srcset="docs/figures/narrow/eq-02.svg"><img src="docs/figures/eq-02.svg" alt="式（2）　归一化 sRGB 通道的分段逆传递，分界值为 0.04045"></picture></p>

<p align="center"><a name="eq-03"></a><picture><source media="(max-width: 620px)" srcset="docs/figures/narrow/eq-03.svg"><img src="docs/figures/eq-03.svg" alt="式（3）　线性 RGB 到 Oklab 的矩阵变换与彩度"></picture></p>

若画面不含有效像素，平均明度 L 超出 [0.05, 0.98]，或明度跨度 S = <i>P</i><sub>95</sub> − <i>P</i><sub>05</sub> 小于 0.10，则剔除该帧。每帧记录平均彩度、跨度 S 和 C < 0.015 的像素占比。三项分别先在组内求均值，再将组均值排序，两端各去掉 ⌊G/10⌋ 项，得到全片统计 C̄、S̄、<i>N</i><sub>0</sub>。

#### 2.2　近中性偏色与场景色的估计

把 0.20 ≤ L < 0.90 等分为七个区间，中心明度从 0.25 到 0.85。设一帧有 N 个有效像素，区间 i 含 <i>n</i><sub>i</sub> 个。将该帧折算为 14 400 个像素，区间计数四舍五入后记为 <i>m</i><sub>i</sub>。仅保留 <i>n</i><sub>i</sub> ≥ 16 且 <i>m</i><sub>i</sub> ≥ 32 的区间。分别取区间内 a、b 的中位数，将所得向量的长度限制在 0.065 以内，记为场景色 P。

把画面划为 4 × 3 块。为降低鲜艳物体对近中性偏色估计的影响，对每个像素按式（4）赋权。块 t 的有效质量 <i>M</i><sub>t</sub> 为该段权重之和乘 14 400/N，<i>v</i><sub>t</sub> 是相应的加权颜色均值。只使用 <i>M</i><sub>t</sub> ≥ 1 的块。

<p align="center"><a name="eq-04"></a><picture><source media="(max-width: 620px)" srcset="docs/figures/narrow/eq-04.svg"><img src="docs/figures/eq-04.svg" alt="式（4）　近中性像素权重和分块偏色的加权估计"></picture></p>

<i>Π</i><sub>r</sub> 把向量长度限制在 r 内，方向不变。分母中的 3 将弱证据向零收缩。若无可用块，改取中位数向量并限长 0.012。B 表征近中性区域的偏色，无法据此直接推断光源色温。

#### 2.3　由覆盖面积和颜色离散度确定帧权重

设 <i>δ</i><sub>i</sub> 为段内像素到未限长中位数向量的距离中位数。小面积或颜色分散的区间在下式中权重较低。各组按该权重分别求 B 和 P 的均值。

<p align="center"><a name="eq-05"></a><picture><source media="(max-width: 620px)" srcset="docs/figures/narrow/eq-05.svg"><img src="docs/figures/eq-05.svg" alt="式（5）　由区间覆盖面积和颜色离散度确定的帧权重"></picture></p>

<a name="paper-3"></a>

### 3　跨镜头的颜色一致性与目标偏色

直接汇总像素会让重复帧较多的镜头占据更大权重。为减弱这一影响，先计算各时间组的颜色均值，再根据组间差异调整权重。以下推导暂略明度区间下标 i。

#### 3.1　时间组加权与离群值抑制

记时间组 g 的场景色和近中性偏色为 <i>P</i><sub>g</sub>、<i>B</i><sub>g</sub>。该组的初始权重等于帧权重之和除以有效帧数。按此权重求出场景色均值，再迭代两轮。每一轮都以初始权重为基准，降低与上一轮均值偏离较大的组的权重。

<p align="center"><a name="eq-06"></a><picture><source media="(max-width: 620px)" srcset="docs/figures/narrow/eq-06.svg"><img src="docs/figures/eq-06.svg" alt="式（6）　按场景色偏差迭代更新的时间组权重"></picture></p>

最后一轮权重 <i>W</i><sub>g</sub> 同时用于计算两个加权均值 <i>B</i><sub>i</sub>、<i>P</i><sub>i</sub>。定义覆盖权重 <i>z</i><sub>i</sub> 和方向一致度 <i>A</i><sub>i</sub>。不同镜头颜色相反时，向量和会抵消，<i>A</i><sub>i</sub> 随之减小。若该段没有观测，求解时跳过此段。

<p align="center"><a name="eq-07"></a><picture><source media="(max-width: 620px)" srcset="docs/figures/narrow/eq-07.svg"><img src="docs/figures/eq-07.svg" alt="式（7）　覆盖权重和跨组色彩方向一致度"></picture></p>

#### 3.2　色相集中度及其对场景色权重的影响

将非中性像素按色相分入 12 个区间。每帧用全部有效像素数归一化，先在组内平均。沿色相环用 [1, 2, 1]/4 平滑，跨组累加后归一化，得到 h。单个色相经平滑后占比为 1/4、1/2、1/4，平方和是 3/8。均匀色相的平方和是 1/12。

<p align="center"><a name="eq-08"></a><picture><source media="(max-width: 620px)" srcset="docs/figures/narrow/eq-08.svg"><img src="docs/figures/eq-08.svg" alt="式（8）　将色相分布平方和归一化并限制到 0 至 1 的色相集中度"></picture></p>

若没有有效色相，令 H = 0。H 越大，场景色在目标偏色中的权重越低。这减弱了大面积红墙或草地对整幅照片的影响，也可能削弱创作者有意营造的单色效果。

#### 3.3　各明度区间的目标偏色

对档位 k，定义场景色占比 u、幅度 s 和各区间的一致度因子 <i>T</i><sub>i</sub>。参数见表 1。组数少时缩小整体幅度，方向一致度低时减小场景色的权重，同时保留部分近中性偏色。

<p align="center"><a name="eq-09"></a><picture><source media="(max-width: 620px)" srcset="docs/figures/narrow/eq-09.svg"><img src="docs/figures/eq-09.svg" alt="式（9）　三档的场景色占比、幅度及一致度因子"></picture></p>

<p align="center"><a name="eq-10"></a><picture><source media="(max-width: 620px)" srcset="docs/figures/narrow/eq-10.svg"><img src="docs/figures/eq-10.svg" alt="式（10）　融合场景色与近中性偏色的目标向量"></picture></p>

> **色相集中的影响**　当 H 从 0 变成 1，高档的场景色占比由 74% 降至 40.7%。该比例只取决于影片统计，与待处理照片无关。

<a name="paper-4"></a>

### 4　三档风格化的参数求解

用四维向量 p = (<i>x</i><sub>s</sub>, <i>y</i><sub>s</sub>, <i>x</i><sub>h</sub>, <i>y</i><sub>h</sub>) 表示阴影、高光两个色轮。每个色轮的强度与色相角分别对应向量的长度与方向。对每个明度区间，CCRE 用 darktable 5.8.0 实测的 2 × 4 局部响应矩阵 <i>R</i><sub>i</sub>，预测中性灰在 a、b 上的偏移。

#### 4.1　阴影与高光色轮的正则化估计

<p align="center"><strong>表 1　三档配方的目标偏色、拟合权重与正则化参数</strong></p>

<p align="center"><img src="docs/figures/table-1.svg" alt="表 1　低中高三档的场景色占比、幅度、一致度指数、覆盖指数、正则项与单端上限。数值见复算段落的 CSV。"></p>

区间 i 的拟合权重 <i>ω</i><sub>i</sub> 等于 <i>z</i><sub>i</sub> 的 <i>β</i><sub>k</sub> 次方。将正则项乘以总权重，避免有效区间减少时正则项的相对影响随之增大。

<p align="center"><a name="eq-11"></a><picture><source media="(max-width: 620px)" srcset="docs/figures/narrow/eq-11.svg"><img src="docs/figures/eq-11.svg" alt="式（11）　阴影、高光色轮正则化加权最小二乘的目标函数"></picture></p>

<p align="center"><a name="eq-12"></a><picture><source media="(max-width: 620px)" srcset="docs/figures/narrow/eq-12.svg"><img src="docs/figures/eq-12.svg" alt="式（12）　求解四个色轮参数的正规方程"></picture></p>

求解上述四元线性方程组后，分别以最暗和最亮的三个区间估计阴影与高光的覆盖程度。每端向量的长度上限为 <i>r</i><sub>k</sub> × min(1, max √<i>z</i><sub>i</sub> / 0.27)。某端缺少观测时，该端强度为零。若总权重接近零，两端均取零向量。最终以向量长度和 atan2 分别计算强度与色相。

#### 4.2　全局彩度与对比度的计算

q 表示经色相集中度和中性像素比例校正的对数彩度比。全局彩度 g 和对比度 c 保留三位小数，参数值 0.10 在界面上显示为 10%。

<p align="center"><a name="eq-13"></a><picture><source media="(max-width: 620px)" srcset="docs/figures/narrow/eq-13.svg"><img src="docs/figures/eq-13.svg" alt="式（13）　考虑色相集中度与中性像素比例的对数彩度比"></picture></p>

<p align="center"><a name="eq-14"></a><picture><source media="(max-width: 620px)" srcset="docs/figures/narrow/eq-14.svg"><img src="docs/figures/eq-14.svg" alt="式（14）　全局彩度与对比度的双曲正切映射"></picture></p>

低、中、高三档依次取 <i>b</i><sub>k</sub> = (0.065, 0.135, 0.22)。q 为负时，<i>a</i><sub>k</sub> 依次为 0.32、0.64、1.00，否则依次为 0.11、0.23、0.38。在相同档位下，降低彩度的幅度上限大于提高彩度的幅度上限。

> **测量值与设计参数**　<i>R</i><sub>i</sub> 来自实测。表 1 的系数、彩度基准 0.035 和跨度基准 0.55 均由设计者选定。高档提高了覆盖较少的区间的相对权重，因而也可能改变色轮方向。

<a name="paper-5"></a>

### 5　依据显影结果调整照片配方

对本就偏暖的照片施加暖色配方，可能加重偏色。“按照片调整 · Beta”以原编辑为基准，通过多次显影估计照片对参数变化的响应。下文将适配前的分档配方称为原档。用户可比较显影结果，自行决定是否采用调整。

#### 5.1　根据原编辑的偏色修正目标值

设 α 为 0 到 1 之间的配方混合比例，f = α × (0.24, 0.50, 0.78)ₖ。按式（4）对照片中各明度区间的像素直接加权，求得近中性偏色 <i>b</i><sub>i</sub>，分母下限为 1。将限幅后的色轮参数代入 <i>d</i><sub>i</sub> = <i>R</i><sub>i</sub>p，可得目标偏色 <i>t</i><sub>i</sub>。

<p align="center"><a name="eq-15"></a><picture><source media="(max-width: 620px)" srcset="docs/figures/narrow/eq-15.svg"><img src="docs/figures/eq-15.svg" alt="式（15）　根据原编辑偏色和档位参数调整目标偏色"></picture></p>

<i>d</i><sub>i</sub> 为零时，目标保留该区间原有的偏色。<i>d</i><sub>i</sub> 的模越大，原有偏色的权重越低。目标彩度和明度跨度分别按比例 f 在原编辑与影片统计值之间插值，目标平均明度取原编辑的平均明度。

#### 5.2　有限差分与有界最小二乘估计

设照片的像素数为 N。区间权重 <i>W</i><sub>i</sub> = min(1, ∑ <i>k</i><sub>j</sub> / (0.015N)) × √<i>z</i><sub>i</sub>，求和只包含区间 i 内的像素。令 Z = max(1, ∑<i>W</i><sub>i</sub>)。Δ 表示候选显影的实测值与目标值之差，<i>b̂</i><sub>i</sub> 表示候选图像的近中性偏色。各项差值经加权后构成残差向量 r。

<p align="center"><a name="eq-16"></a><picture><source media="(max-width: 620px)" srcset="docs/figures/narrow/eq-16.svg"><img src="docs/figures/eq-16.svg" alt="式（16）　由彩度、跨度、平均明度和区间偏色组成的残差向量"></picture></p>

在长边 480 像素的预览中，先测量原档的残差 <i>r</i><sub>0</sub>，再施加最多六次单方向扰动。对每个启用的色轮，分别沿当前方向及其垂直方向扰动，另测全局彩度与对比度的响应。以各次扰动引起的残差变化为列组成矩阵 J，以扰动步长为单位求解增量 x。

<p align="center"><a name="eq-17"></a><picture><source media="(max-width: 620px)" srcset="docs/figures/narrow/eq-17.svg"><img src="docs/figures/eq-17.svg" alt="式（17）　带边界和正则项的有限差分最小二乘增量"></picture></p>

若原编辑的明度跨度低于 0.025 或起始残差范数低于 0.003，则保留原档。否则按坐标下降法迭代，最多 14 轮，单轮最大位移小于 0.001 时停止。若增量范数低于 0.01，则不再试算。其余情况下，在当前预览分辨率下分别检验完整增量和一半增量。

#### 5.3　候选配方的接受条件

候选的残差范数相对原档须下降超过 0.001。与原编辑相比，平均明度变化的绝对值不得超过 0.045，近黑和亮端近截断的面积占比增幅均不得超过 0.3 个百分点。对 8 位 RGB，最大通道值 ≤ 2 计近黑，≥ 254 计亮端近截断。合格候选中选择残差范数更小者。

> **适配的保护范围**　若两个候选均未通过，程序保留原档。原档本身仍可能超限。高亮衣物、人物肤色和有意保留的特殊光线仍需人工判断。

<a name="paper-6"></a>

### 6　已知分色的复现实验

为获得可核对的参考值，实验在画面副本上施加已知的阴影与高光分色。单片估计只接收处理后的画面。将估计配方和已知配方分别应用于独立色彩图版，按式（1）在 32 × 32 个色块中心计算复现误差。未给出建议的观测沿用原编辑，仍计入平均误差。

#### 6.1　单片估计与同源拟合的输入条件

**共同分色**根据不同图块中颜色随明度的变化估计共有偏色。该方法在两种局部照明约束下分别回归，再依次剔除各时间组以检查估计的稳定性。可用组不足四个时不输出共同分色。**色调参考**还利用局部亮度梯度与颜色变化，校正阴影和高光互相牵引的问题。不同构图较少时沿用 R16 的保守估计，构图数量充足时采用 R22。**画面取色**直接拟合画面颜色，保留更多场景本身的偏色。

**同源拟合**要求处理前后的画面严格对齐。先核对 16 × 9 网格亮度结构，最多取 1 120 对样本，用 17³ sRGB 响应表近似两区分色，按残差降权，做至多四次有限差分更新。配准不合格或改善不足时拒绝替换。表中仅比较单片估计方法。

#### 6.2　三种单片估计方法的复现误差

从已用于开发的九个影片来源各取九个新时间组，每组四帧。九个来源与 37 种处理构成 333 个条件。每个条件均保留原照明和模拟局部彩光两个版本。每个版本分别测量未经压缩、缩至宽 320 像素的画面，以及经 H.264 再压缩、缩至宽 160 像素的画面。每种方法共得到 1 332 次相关观测。

<p align="center"><strong>表 2　已知两区分色的图版误差及相对原编辑的变化</strong></p>

<p align="center"><img src="docs/figures/table-2.svg" alt="表 2　以原编辑为参照，比较共同分色、色调参考与画面取色的误差和变化次数。数值见复算段落的 CSV。"></p>

误差减小或增大超过 0.000001 时，分别计为改善或变差。末列为变差的子集。各次观测等权，误差见式（1）。

与原编辑相比，色调参考的平均误差从 1.3620 降至 1.0285，但有 122 次观测的误差增大。增幅超过 0.5 的 12 次均来自只改变阴影的条件。共同分色的误差仅在 6 次观测中增大，同时有 1 131 次未给出建议。比较变差次数时，还应考虑各方法给出建议的频率。

> **适用范围**　这些片段来自已有影片，且参与了版本选择。该实验衡量的是已知分色的复现误差，无法据此判定三档风格化配方的审美优劣。

<a name="results"></a>

<a name="paper-7"></a>

### 7　全局彩度无法单独解释档位差异

每部影片或剧集等分为 12 个时间组，每组抽取四帧，排除黑边。十个来源共抽取 480 帧，115 个时间组的 456 帧符合条件。30 份配方均通过参数检查。按 √<i>z</i><sub>i</sub> 加权计算各区间预测偏移的均方根，十个来源的结果均逐档增加。

#### 7.1　等比例缩放未能复现高档色轮参数

将阴影与高光色轮的直角坐标合并成四维向量，低档与高档分别记为 <i>p</i><sub>L</sub> 和 <i>p</i><sub>H</sub>。若高档与低档成比例，按最佳倍数 k* 缩放后，残差 ε 应为零。十个来源的 ε 均大于零，范围为 0.00422 至 0.01977。

<p align="center"><a name="eq-18"></a><picture><source media="(max-width: 620px)" srcset="docs/figures/narrow/eq-18.svg"><img src="docs/figures/eq-18.svg" alt="式（18）　高档色轮向低档色轮方向投影的最佳倍数及残差"></picture></p>

#### 7.2　匹配全局彩度参数后仍有图像差异

将其中平均彩度最高与最低的两部作品分别与六张 RAW 照片配对，每档共 12 组。照片涵盖人像、逆光、草坡、偏暖树林、蓝光水母和高调海滩。实验使用 darktable 5.8.0 在 CPU 上显影，长边为 960 像素，混合比例为 100%。

<p align="center"><img src="docs/figures/plot.svg" alt="图 1　低、中、高档的平均变化量。原档分别为 1.220、2.172、3.235，按照片调整后分别为 2.190、3.264、4.138。"></p>

<p align="center"><strong>图 1　</strong>三档配方相对原编辑的平均颜色变化量 <i>D</i></p>

先对图内像素取均值，再对 12 组配对等权平均。<i>D</i> 越大，改动越大。

对相邻两档，保留较低档的色轮和对比度，仅将全局彩度参数替换为较高档的值，生成对照图。对照图与实际较高档显影结果之间的 D 在 24 次测量中介于 0.263 与 1.263 之间，中位数为 0.634。两者的差异无法仅由全局彩度参数解释。该对照不能单独量化色轮与对比度各自的贡献。

#### 7.3　适配后超限次数减少，一组配对出现档位次序反转

在 36 次适配中，35 次接受新配方，1 次保留原档。至少一项指标超限的结果由 3 个降至 0 个。偏暖树林照片在高档下的亮端近截断面积占比相对原编辑的增幅由 4.488 个百分点降至 0。适配前，12 组配对的 D 均逐档增加，适配后有 11 组保持这一次序。低彩度影片与高调海滩照片配对时，低、中、高档的 D 分别为 0.922、0.875、1.352。

> **目标偏色与变化量**　适配以减小目标残差为准。若原编辑与电影的偏色方向相反，达到目标可能需要对原编辑作更大幅度的调整。

<a name="paper-8"></a>

### 8　海岸照片与双色块的分档对照

<a name="coast"></a>

#### 8.1　海岸照片的冷暖变化

在同一张海岸照片上，低档保留了海面与草地原有的冷暖关系。中档下，前景草丛和小径的受光面略微转暖。高档下，草丛的黄褐色更明显，远处海面仍偏冷。

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/figures/coast-dark.png">
    <img src="docs/figures/coast.png" width="850" alt="海岸照片的四幅等尺寸预览。左上为原编辑，右上为低档，左下为中档，右下为高档。随档位升高，受光草地逐渐转暖，远处海面仍偏冷">
  </picture>
</p>

<p align="center"><strong>图 2　</strong>同一张海岸照片在原编辑和三档配方下的暗房预览</p>

<p align="center">查看单张原图　<a href="docs/manual/base.png">原编辑</a>　·　<a href="docs/manual/grade0.png">低档</a>　·　<a href="docs/manual/grade1.png">中档</a>　·　<a href="docs/manual/grade2.png">高档</a></p>

照片与 24 秒演示片所用的四张样片均来自公开的 CC0 素材<sup><a href="#ref-4">[4]</a></sup>。本例未计入图 1。

#### 8.2　双色块的明暗分色与全局彩度

将 64 × 32 像素的画面均分为上下两个色块，Oklab 坐标依次为 (0.25, 0, 0.02) 和 (0.85, 0, −0.02)。转换为 16 位显示 RGB 后，用发布源码的测色函数计算各档参数。

<p align="center"><strong>表 3　双色块输入下的预测偏移与模块参数</strong></p>

<p align="center"><img src="docs/figures/table-3.svg" alt="表 3　双色块输入在三个档位下的暗部与亮部预测偏移、全局彩度和对比度。数值见复算段落的 CSV。"></p>

随档位升高，模型预测的中性灰在暗部向黄偏移、在亮部向蓝偏移，偏移幅度均增大，而全局彩度参数逐档降低。按式（18）计算，最佳倍数为 3.075297，残差为 0.001991。

<a name="paper-9"></a>

### 9　讨论与结论

#### 9.1　样本选择与推断范围

在十个影片来源中，只有一个来源生成的配方提高了全局彩度，所有配方都降低了对比度。图 1 因而未覆盖提高对比度的情况。三个来源出现色彩标签异常提示，杜比视界素材还涉及两种色彩解释方式。输入信号、色彩管理或解码方式的差异都可能改变结果。

实验有意选择彩度处于两端的影片和六张特定场景的照片。同一张照片多次参与比较，观测之间存在相关性，因而这里只报告描述性统计。实验未进行人工盲评或大范围跨片源留出验证，也未逐项检验所有超参数的贡献。混合光照下的偏色、人物肤色和局部高彩度物体仍需逐图判断。

<a name="reproduce"></a>

#### 9.2　复算方法与数据可用性

表 3 的输入由程序生成，无需影片、图库或照片。复算时，前三行输出依次对应低、中、高档，最后一行给出式（18）的最佳倍数 3.075297 和残差 0.001991。

**公开数据**　[表 1　分档参数](docs/data/table-1.csv)　·　[表 2　复现误差](docs/data/table-2.csv)　·　[表 3　双色块结果](docs/data/table-3.csv)　·　[图 1　变化量](docs/data/plot.csv)

<details>
<summary><strong>复算表 3 的命令与源码索引</strong></summary>

按仓库说明准备 Windows x64 构建环境，在源码根目录运行以下测试。`--nocapture` 会把各档参数和拟合残差打印在终端里。

```shell
cargo test --locked --release --lib paper::two_patch_example -- --nocapture
```

- [双色块输入与输出](src/paper.rs)　·　[分区测色](src/color.rs)　·　[三档求解](src/model/style.rs)　·　[响应矩阵](src/response.rs)
- [按照片调整](ui/style.js)　·　[空间分色](src/model/spatial.rs)　·　[色调参考](src/model/reference.rs)
- [同源拟合](src/model/inverse.rs)　·　[样式与 LUT 输出](src/lut.rs)

</details>

表 2 和图 1 分别汇总自既有受控实验和显影记录。公开源码沿用了测量时的三档求解与照片适配算法。本次重新编译后未完整重复历史实验。原始影片、研究照片、工程与逐项测量记录未公开，读者可依照相同的取样和对照方法在自有素材上重复实验。

#### 9.3　结论

CCRE 将不同明度区间的电影配色转换为阴影与高光色轮、全局彩度和对比度。三档分别调整目标偏色的构成、区间权重与色轮上限。在本组照片上，匹配全局彩度参数后，档位之间仍有可测的颜色差异。照片适配减少了超限次数，也可能改变原有的档位顺序。摄影者可在暗房中继续调整各项参数，并根据实际显影结果决定取舍。

#### 参考文献与示例来源

<a name="ref-1"></a>

[1] Reinhard E, Ashikhmin M, Gooch B, Shirley P. [Color Transfer between Images](https://doi.org/10.1109/38.946629). IEEE Computer Graphics and Applications, 2001, 21, 34–41.

<a name="ref-2"></a>

[2] Ottosson B. [A perceptual color space for image processing](https://bottosson.github.io/posts/oklab/). 2020. Oklab 定义与变换矩阵。

<a name="ref-3"></a>

[3] W3C. [CSS Color Module Level 4](https://www.w3.org/TR/css-color-4/#color-conversion-code). sRGB 传递函数及颜色转换示例。

<a name="ref-4"></a>

[4] RevelRAW. [Sample RAW Files](https://github.com/tellodaniel/revelraw-sample-raw-files). 图 2 和使用手册选取其中的 CC0 样片。

<a name="build"></a>

## 从源码构建

已验证的环境为 Windows x64、Visual Studio 2022 的 x64 C++ 工具与 Windows SDK、Rust 1.99.1（MSVC）和 Node.js 24.22.1。Node.js 用于测试照片适配算法。前端文件位于 `ui/`，无需另装 npm 依赖。

在 x64 Developer PowerShell 中进入源码根目录，运行以下命令。

```powershell
.\tools\build.ps1 -Test
```

脚本按 `Cargo.lock` 获取依赖，运行 Rust 和 JavaScript 测试，将可执行文件、桥接文件、文档和许可说明放入 `dist/`。依赖已缓存时可加 `-Offline`。启动前按[开始使用](#start-here)配置视频解码器和显影工具。

- [单独阅读使用手册](docs/handbook.md)　·　[单独阅读论文](docs/methods.md)
- [暗房桥接源码](bridge/)　·　[桥接代码许可](bridge/COPYING.txt)　·　[第三方组件与示例素材](THIRD_PARTY.md)

## 第三方组件与开源协议

感谢 [darktable](https://www.darktable.org/)、[FFmpeg](https://ffmpeg.org/) 与 [Tauri](https://tauri.app/) 社区。下面列出各组件的用途和许可，部分工具需另行安装。

- **桌面界面与文件对话框**　Tauri、tauri-build、wry · MIT 或 Apache-2.0，tao · Apache-2.0，rfd · MIT
- **Windows 窗口和网页运行环境**　windows-sys · MIT 或 Apache-2.0，[webview2-com](https://github.com/wravery/webview2-rs) · MIT，[Microsoft Edge WebView2 SDK](https://www.nuget.org/packages/Microsoft.Web.WebView2/) 与[运行时](https://developer.microsoft.com/microsoft-edge/webview2/)遵循 Microsoft 相应条款
- **影片解码与取帧**　[FFmpeg](https://ffmpeg.org/legal.html) · LGPL-2.1-or-later，使用 GPL 组件时按具体构建的许可执行。需另行提供
- **RAW 显影与暗房联动**　[darktable](https://www.darktable.org/about/) 及其模块 · GPL-3.0-or-later，需另行安装。[CCRE 桥接代码和 Lua 脚本](bridge/) · [GPL-3.0-or-later](bridge/COPYING.txt)
- **暗房脚本、内存与线程**　[Lua 5.4](https://www.lua.org/license.html) · MIT，[GLib](https://docs.gtk.org/glib/) · LGPL-2.1-or-later，[winpthreads](https://github.com/mingw-w64/mingw-w64/blob/master/mingw-w64-libraries/winpthreads/COPYING) · MIT 及附带的 BSD 条款。均由 darktable 安装提供
- **工程读写和数据转换**　serde、serde_json、regex、base64、flate2、uuid · MIT 或 Apache-2.0，quick-xml · MIT
- **编译与测试**　[Rust 标准库](licenses/RUST-STANDARD-LIBRARY.html) · MIT 或 Apache-2.0 及随附条款，[Node.js](https://github.com/nodejs/node/blob/main/LICENSE) · MIT 及随附条款。Visual Studio C++ 工具、运行库和 Windows SDK 适用 Microsoft 相应条款
- **文档排版**　[KaTeX](licenses/KATEX.txt) · MIT，用于 PDF 公式。[Tectonic](https://github.com/tectonic-typesetting/tectonic/blob/master/LICENSE) · MIT 及其依赖的相应条款，用于编译网页版的 LaTeX 公式。[PyMuPDF](https://pymupdf.readthedocs.io/en/latest/about.html#license-and-copyright) · AGPL 或商业许可，用于导出矢量图。排版工具无需随程序安装
- **示例素材**　[RevelRAW](https://github.com/tellodaniel/revelraw-sample-raw-files) 中用于论文和手册的样片 · CC0-1.0

[第三方组件说明](THIRD_PARTY.md) · [224 个 Rust 依赖及许可文本](licenses/DEPENDENCIES.txt) · [桥接程序构建说明](bridge/BUILD.md)

各项许可适用于对应组件。除已标注许可的部分外，CCRE 自有代码尚未指定开源许可证。CCRE 是独立项目。
