# CCRE 使用手册

**从影片取色到照片显影**　·　Windows x64　·　0.1.0　·　darktable 5.8.0　·　[手册 PDF](CCRE-使用手册.pdf)

用一张照片走完第一次调色。先选影片里的光线和色彩，再比较三档效果，最后在 darktable 中保留喜欢的版本。

<a name="manual-index"></a>

## 操作目录

第一次使用，按第 3 至 8 页走一遍，再到第 11 页保存照片。已经有调色结果时，直接点下方条目跳转。

- 03　[第一次启动](#manual-start)　准备软件、影片和一张照片
- 04　[认识工作区](#manual-workspace)　认清监视器、时间轴和颜色面板
- 05　[从影片提取配色](#manual-read)　核对输入、分析全片或单个镜头
- 06　[连接 darktable，打开照片](#manual-connect)　让 CCRE 跟随当前暗房照片
- 07　[三档风格怎么选](#manual-compare)　在同一张照片上看低、中、高三档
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

## 03　第一次启动

> **下载版说明**　公开安装包提供 CCRE 和暗房桥接文件。请从 [FFmpeg 下载页](https://ffmpeg.org/download.html) 获取 Windows 版本，将解压后的 `ffmpeg.exe` 放到 `CCRE.exe` 旁边。

准备一段能在本机读取的视频，再选一张有明暗层次的照片。先用短片走通流程，熟悉之后再分析长片。

<p align="center"><img src="manual/scene0.jpg" alt="海岸" width="23%"> <img src="manual/scene1.jpg" alt="花田" width="23%"> <img src="manual/scene2.jpg" alt="落日" width="23%"> <img src="manual/scene3.jpg" alt="雪林" width="23%"></p>

本书用四幅公开样片组成 24 秒演示短片，每个画面持续 6 秒。练习时可换成自己的素材。

### 1　把程序完整解压到可写的文件夹

将解压得到的四个程序和桥接文件与单独下载的 `ffmpeg.exe` 放在同一层。程序会在旁边创建数据目录。保留随包说明和许可文件。界面需要 Microsoft Edge WebView2 运行时。

<code>CCRE.exe　ffmpeg.exe　ccre-preview.exe　ccre-snapshot.dll　ccre.lua</code>

### 2　准备 darktable

只分析影片可直接启动 CCRE。照片联动需要另装 <strong>darktable 5.8.0 Windows x64</strong>，建议用默认安装位置并确认包含 Lua 和 MCP 组件。若已单独打开暗房，请先保存工作并正常退出，到第 6 页再由 CCRE 启动。

### 3　打开程序，拖入影片

双击 <code>CCRE.exe</code>，将视频拖进左下方的项目面板。也可以点右上角的<strong>导入影片</strong>，或按 <kbd>Ctrl + I</kbd> 选择文件。

### 4　检查画面

左下方应出现素材缩略图，上方监视器显示电影，底部可以拖动播放头。若右侧提示色彩标签不完整，先到[第 5 页](#manual-read)核对输入。

> <strong>本地处理</strong>　影片只用于读取画面，程序不处理音轨。试色使用暗房工作副本。点击创建版本前，CCRE 的临时调整不会写进原编辑。

<a name="manual-workspace"></a>

## 04　认识工作区

先看上方画面，在下方确定要分析的时间范围，再用右侧面板取色。右下角的蓝色按钮会随分析范围改变名称。

<p align="center"><a href="manual/workspace.png"><img src="manual/workspace.png" width="850" alt="打开短片后的工作区，监视器在上，项目和取样范围在下，右侧为 CCRE 颜色"></a></p>

<p align="center">图 1　影片已经载入，尚未分析。此时“低、中、高”呈灰色，先点右下角的“分析全片”。</p>

1. **监视器**　点上方标签，在电影、固定帧和暗房照片之间切换。
2. **项目**　单击缩略图选择影片。点“选段”找回保存的片段。
3. **取样范围**　拖动播放头找画面。分析后可在“色调与代表帧”里挑场景。
4. **CCRE 颜色**　从上往下确认输入、取样和风格。向下滚动可找到照片影调。

> <strong>找不到某个面板</strong>　打开顶部的“视图”，点“重置布局”。再次用快捷键找镜头前，先点一下电影画面或时间轴，让光标离开输入框。

<a name="manual-read"></a>

## 05　从影片提取配色

先决定这次想要整部影片的色彩倾向，还是某个镜头的光线。黄昏和夜景差别很大时，分别分析更容易看清各自的特点。

### 先核对输入色彩

有可靠标签时沿用自动识别。标签不完整时，按片源资料确认色彩空间与信号范围。示例短片按 SDR、Rec.709、限幅制作，已知这些信息才手动选用图中设置。

<p align="center"><img src="manual/input.png" alt="输入色彩，手动指定 SDR Rec.709、限幅和仅 CPU" width="305"></p>

<p align="center">图 2　示例短片的输入设置</p>

### 1　取整部影片的颜色

展开<strong>取样设置</strong>，分析范围选<strong>整部影片</strong>，采样方式选<strong>等时分组 · 每组 4 帧</strong>。长片先试默认的 60 秒间隔上限。点<strong>分析全片</strong>，等底部出现分析完成的提示。

### 2　只取一个镜头时，改用选区

将播放头放到想要的画面，按 <kbd>X</kbd> 搜索前后硬切。逐帧核对边界，必要时用 <kbd>I</kbd> 标记首帧、<kbd>O</kbd> 标记尾帧。选<strong>入点至出点</strong>，点<strong>分析选区</strong>。两个标记所在的帧都包括在内。

### 3　挑选参考，先试中档

在<strong>电影风格化</strong>下拉框中选整段，或者选择分析得到的某组相似画面，点<strong>中</strong>。按 <kbd>F</kbd> 到照片页查看效果。改变输入、时间范围或取样框后，重新分析再选档。

### 读懂取样结果

本例把间隔上限设为 2 秒。24 秒短片分成 12 个时间组，每组取 4 帧，共 48 帧。各时间组等权。过亮、过暗或明暗变化不足的画面可能不参与风格计算。

> <strong>同一张缩略图，两种用法</strong>　打开“色调与代表帧”，找到“相似色调”。在电影页点缩略图可定位镜头，按 <kbd>X</kbd> 复核边界。在 darktable 照片页点缩略图或名称，当前照片就会换上这组电影风格，右侧下拉框同步选中。首次未选档时使用中档。

<a name="manual-connect"></a>

## 06　连接 darktable，打开照片

按 <kbd>F</kbd> 或点监视器上方的 <strong>darktable</strong>。第一次切换到照片页时，画面中央有一个启动按钮。

<p align="center"><a href="manual/link.png"><img src="manual/link.png" width="850" alt="尚未连接的照片页，启动 darktable 并连接按钮在画面中央"></a></p>

<p align="center">图 3　初次连接。下方的对比和创建版本按钮要等照片载入后才能使用。</p>

### 1　在 CCRE 里启动暗房

点<strong>启动 darktable 并连接</strong>。若遇到已在运行的提示，先在原来的 darktable 中保存并正常退出，再回来重试。

### 2　在 darktable 中打开照片

若还没入库，用 darktable 的导入功能添加照片。双击图库缩略图进入暗房，先校正曝光和白平衡。CCRE 的“原编辑”就是这时的画面，包含已有调整。

### 3　切回 CCRE，等清晰预览

看到照片名和图像尺寸后，核对是不是刚打开的照片。拖动参数时会先显示快速预览，松手后再生成清晰图。换图时也要等这一步完成。

> <strong>只想返回电影</strong>　再按 <kbd>F</kbd> 即可。点“断开”会结束照片联动，darktable 窗口仍然保留。要重新连接，请先正常退出独立运行的 darktable。

<a name="manual-compare"></a>

## 07　三档风格怎么选

先看左上角的原编辑，再比较草丛的暖色、天空的蓝和小路的暗部。以下四幅图来自同一张照片、同一段分析，混合均为 100%，未使用按照片调整。

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="figures/coast-dark.png">
    <img src="figures/coast.png" width="850" alt="海岸照片的四幅等尺寸预览。左上为原编辑，右上为低档，左下为中档，右下为高档。随档位升高，受光草地逐渐转暖，远处海面仍偏冷">
  </picture>
</p>

<p align="center">查看单张原图　<a href="manual/base.png">原编辑</a>　·　<a href="manual/grade0.png">低档</a>　·　<a href="manual/grade1.png">中档</a>　·　<a href="manual/grade2.png">高档</a></p>

- **原编辑**　当前暗房里的照片。比较时先记住云的亮度和沙地的颜色。
- **低档**　偏重多次出现的轻微偏色。想保留现场的冷暖关系，可从这里开始。
- **中档**　兼顾光线和场景色。这张图里，草地略暖，远处海面仍偏冷。
- **高档**　更多采用场景颜色。看近处金色的草和阴影，判断是否偏暖。

### 为什么换档后色相也会变

CCRE 将取样画面分成七个明度区间，分别统计接近灰色的区域和场景颜色。每档独立计算阴影、高光的色相和强度，再根据影片的彩度、色相分布和明暗跨度调整照片影调。

> <strong>固定档位，比较不同色调</strong>　在照片页用“电影风格化”下拉框换组，下方缩略图同步高亮。档位、混合比例、拉帘和缩放保持不变。按 <kbd>Ctrl + Z</kbd> 撤销。

<a name="manual-wipe"></a>

## 08　拖动拉帘，比较原版和修改版

<p align="center"><a href="manual/tools.png"><img src="manual/tools.png" width="850" alt="照片工具栏，从左往右依次是电影、原编辑、拉帘对比"></a></p>

照片清晰后，点“原编辑”右侧的<strong>拉帘对比</strong>。<br>每次都点同一个位置，按钮名称会改变。

### 第一次点　左右对比

左边是原编辑，右边是临时配方。

<p align="center"><a href="manual/left.png"><img src="manual/left.png" width="850" alt="竖直分界线居中，按住中间手柄向左或向右拖动"></a></p>

### 第二次点　上下对比

上方是原编辑，下方是临时配方。

<p align="center"><a href="manual/top.png"><img src="manual/top.png" width="850" alt="水平分界线居中，按住中间手柄向上或向下拖动"></a></p>

### 第三次点　关闭拉帘

回到整张修改版。拖动只影响查看，不会改变配方。要创建暗房版本，先关闭拉帘并等清晰预览完成。更换照片或修改暗房历史也会结束对比。

> <strong>精细移动</strong>　按住中间手柄拖动，双击回到中央。选中手柄后，用对应方向键移动 1%，按住 <kbd>Shift</kbd> 移动 10%。<kbd>Home</kbd> 显示完整配方，<kbd>End</kbd> 显示完整原编辑。

<a name="manual-tune"></a>

## 09　把配方调到合适的程度

整体效果太浓，先降低混合。只有暗部或亮部偏色，再动对应的色轮。

### 先减少混合

找到两个色轮下方的<strong>混合</strong>。试着从 100% 拉到 50%，看肤色、白墙、云层有没有变得自然。0% 显示原编辑，双击滑块回到 100%。

下拉框中的<strong>强度</strong>按比例缩小色轮、彩度和对比度参数。<strong>混合</strong>控制整层的不透明度，两者在高饱和区域的观感可能不同。

### 再判断问题出在哪一端

点“阴影”旁的眼睛暂时关闭这一端。若暗处的偏色消失，重新打开，把阴影色轮上的点向圆心移。高光也可以同样检查。

绕圆心转动会改变色相，离圆心越远作用越强。双击圆盘重置该端。点眼睛只切换开关，保留数值。

### 最后看明暗和彩度

展开<strong>照片影调</strong>。全局彩度控制颜色的浓淡，对比度改变明暗之间的差别。每次动一项，松手等画面清晰，再用拉帘比较。

想退回上一步，按 <kbd>Ctrl + Z</kbd>。要清空整套临时调整，点混合滑块右侧的复位按钮。

<p align="center"><img src="manual/palette.png" alt="CCRE 颜色面板，已选整部影片和中档，阴影与高光色轮下面是混合滑块" width="305"></p>

<p align="center">图 4　右侧颜色面板。档位下面的色条从左到右显示中性灰从暗到亮的预计偏色。</p>

> <strong>人像怎么检查</strong>　让分界线经过面部与背景，观察亮面和暗面。若背景舒服但脸偏黄，先降低混合，再单独检查高光。局部肤色仍需在暗房里判断。

<a name="manual-adapt"></a>

## 10　同一套颜色，换照片后怎么办

照片里已有的光色会影响结果。例如，暖色配方叠在落日人像上可能显得过黄。先看原编辑，再决定是换参考、降低混合，还是让程序重新试算。

<p align="center"><img src="manual/adjust.png" alt="按照片调整后的面板，对照原编辑、原档和调整后的彩度与明暗跨度" width="305"></p>

<p align="center">图 5　海岸照片的试配结果。可在面板中查看前后数值。</p>

### 按照片调整 · Beta

在<strong>电影风格化</strong>里选档，连接照片，等清晰预览出现。点<strong>按照片调整 · Beta</strong>。程序会测量原有偏色，试调色轮、彩度和对比度，再用暗房预览复核。

找不到合适的候选就保留原档。测量时可点“取消试配”。采纳后按 <kbd>Ctrl + Z</kbd> 可以撤销。

### 读懂这次结果

<p align="center"><img src="figures/adapt.svg" width="540" alt="按照片调整示例。原编辑的彩度和明暗跨度为 0.033、0.463，原档为 0.037、0.443，调整后为 0.040、0.443。"></p>

这次颜色稍浓，明暗跨度在显示精度内没变。跨度指明度第 95 与第 5 百分位之差，反映画面里较亮与较暗区域相隔多远。

### 只想调整浓淡和反差

在<strong>照片影调</strong>里选择目标，点<strong>按照片试配</strong>。它保留当前色轮，尝试改变全局彩度与对比度。适合已经喜欢现有冷暖关系的照片。

> <strong>最后用眼睛决定</strong>　数值衡量画面分布，程序不会识别人脸或衣物。荧光衣服、霓虹灯等局部颜色需要单独检查。试配不会自动创建版本。

<a name="manual-apply"></a>

## 11　保留修改版，导出照片

先在 CCRE 创建暗房版本，再回到 darktable 导出照片。原编辑会保留。

<p align="center"><a href="manual/photo.png"><img src="manual/photo.png" width="850" alt="照片已连接，照片下方一行的最右端是蓝色的创建暗房版本按钮"></a></p>

<p align="center">图 6　核对左下角的照片名称。关闭拉帘，退出“原编辑”，再点照片下方右侧的“创建暗房版本”。</p>

<p align="center"><a href="manual/version.png"><img src="manual/version.png" width="460" alt="创建新的暗房版本确认框，显示当前照片、色轮、彩度、对比度和混合比例"></a></p>

### 核对后再确认

检查照片名和混合比例，点<strong>创建版本</strong>。原版本保留。darktable 会同步编辑到图库，并可能按设置更新 XMP 旁车文件。相机原文件保持不变。

### 要得到 JPEG 照片

回到 darktable，在图库中选择刚创建的新版本，打开导出面板。选好输出文件夹、文件名和 JPEG 格式，再执行导出。打开生成的照片，放大检查高光、暗部和肤色。

<a name="manual-export"></a>

## 12　下次继续，或把配方用到别处

保留影片和取样设置用<strong>保存工程</strong>。想给另一张照片用同一套颜色，导出 darktable 样式。要生成可看的图片，请看[第 11 页](#manual-apply)。

<p align="center"><a href="manual/export.png"><img src="manual/export.png" width="460" alt="CCRE 导出对话框，提供 darktable 样式、3D LUT、完整分析记录和逐帧数据"></a></p>

<p align="center">图 7　导出配方。此例含照片影调，3D LUT 选项不可用。</p>

### 保留工程　<code>.ccre</code>

按 <kbd>Ctrl + S</kbd> 保存素材路径、选段、标记、取样设置与配方。下次按 <kbd>Ctrl + O</kbd> 打开，按需重新分析。移动影片前先记住原位置。

### 复用样式　<code>.dtstyle</code>

按 <kbd>Ctrl + M</kbd>，选择<strong>darktable 样式</strong>，输入名称，点<strong>另存为</strong>。在 darktable 中导入样式并应用到另一张照片，检查白平衡和模块顺序。

### 其他导出格式

- <code>.cube</code>　17³ 的 sRGB 近似转换。先让全局彩度和对比度都为零，图层不透明度为 100%。需要完整保留影调和混合时，请用样式。
- <code>.json</code>　保存分析记录、分组统计和当前配方，适合复核取样和参数。
- <code>.csv</code>　保存逐帧时间戳和测量数据，便于在表格里检查取样结果。

> <strong>分享前检查</strong>　工程和 JSON 可能包含本机路径，导出文件名可能带有素材名。对外发布前检查内容、文件名和图片元数据。导出起始目录为程序旁的 <code>Exports</code>。

<a name="manual-clips"></a>

## 13　保存两套配方，来回比较

同一部影片有时既有夕阳，也有冷光雪景。把两个镜头分别存为选段，就能在同一张照片上比较，不需要凭记忆调回上一组参数。

<p align="center"><a href="manual/scene2.jpg"><img src="manual/scene2.jpg" width="590" alt="演示短片中的暖色落日"></a></p>

<p align="center">选段 A　落日，演示短片第 12 至 18 秒</p>

<p align="center"><a href="manual/scene3.jpg"><img src="manual/scene3.jpg" width="590" alt="演示短片中的林间雪景"></a></p>

<p align="center">选段 B　雪林，演示短片第 18 至 24 秒</p>

### 1　保存第一个选段

在电影页用 <kbd>I</kbd> 和 <kbd>O</kbd> 选好镜头。知道时间时也可按 <kbd>Ctrl + G</kbd>，输入起点和结束边界，例如 12 和 18 秒。结束边界上的画面留给下一段。按 <kbd>Ctrl + Enter</kbd> 保存，双击选段名称改名。

### 2　把当前效果存到这一段

在“取样设置”中选<strong>入点至出点</strong>，点<strong>分析选区</strong>，选档并调好混合。确认左下“选段”面板只选中了这一段，点颜色面板的<strong>存入选段</strong>。缩略图左上角会出现“配方”。

### 3　用第二段重复，再切到照片

另选一个镜头，保存为新选段，分析并存入另一套配方。按 <kbd>F</kbd> 显示照片，轮流点两张缩略图左上角的<strong>配方</strong>，等预览更新。选中片段本身不会替换配方。

> <strong>关闭前保存工程</strong>　按 <kbd>Ctrl + S</kbd> 保留这两套选段配方。调出配方时，当前照片和播放头的位置保持不变。拉帘比较的左侧或上方始终是暗房原编辑。

<a name="manual-help"></a>

## 14　遇到问题时先检查这里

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

### 退出时会清理什么

正常退出会释放暗房工作副本。同一目录下最后一个 CCRE 实例退出时会清理显影内核缓存，等内置浏览器关闭后再清理网页和图形缓存。占用中的文件留到下次正常退出时重试。

工程、导出、照片、图库和面板布局都会保留。下次首次显影可能稍慢。

> <strong>无需手动清空数据目录</strong>　里面还有界面设置。关闭 CCRE 不会强制关闭 darktable。若取消退出，当前工作可以继续。

<a name="manual-keys"></a>

## 15　快捷键速查

按键作用取决于当前面板。要逐帧移动，先点时间轴。要精细移动拉帘，先点分界线中央的手柄。

### 文件与画面

- <kbd>Ctrl + I</kbd>　/　<kbd>Ctrl + O</kbd>　导入影片，打开工程
- <kbd>Ctrl + S</kbd>　/　<kbd>Ctrl + M</kbd>　保存工程，导出配方或分析数据
- <kbd>F</kbd>　/　<kbd>F1</kbd>　切换照片与电影，打开软件内帮助
- <kbd>Ctrl + Z</kbd>　/　<kbd>Ctrl + Shift + Z</kbd>　撤销、重做 CCRE 中的操作

### 播放与取样

- <kbd>空格</kbd>　/　<kbd>J　K　L</kbd>　播放或暂停，倒放、停止、正放
- <kbd>左、右方向键</kbd>　前后逐帧查看，按住 Shift 一次移动 5 帧
- <kbd>X</kbd>　/　<kbd>Esc</kbd>　查找当前镜头，取消搜索或退出工具
- <kbd>I</kbd>　/　<kbd>O</kbd>　设置入点、出点，包含两个边界上的画面
- <kbd>Ctrl + G</kbd>　/　<kbd>Ctrl + Enter</kbd>　输入精确时段，保存选段。输入时段不含结束边界
- <kbd>R</kbd>　/　<kbd>D</kbd>　框选取样区，读取像素颜色
- <kbd>P</kbd>　/　<kbd>Q</kbd>　固定参考，在原画与固定参考之间切换

### 选中拉帘手柄后

- <kbd>方向键</kbd>　/　<kbd>Shift + 方向键</kbd>　沿当前方向移动分界线，每步 1% 或 10%
- <kbd>Home</kbd>　/　<kbd>End</kbd>　整张显示临时配方，整张显示原编辑
- <kbd>双击分界线</kbd>　将分界线恢复到画面中央

> <strong>版本与示例</strong>　CCRE 0.1.0 · Windows x64 · darktable 5.8.0。书中照片来自 RevelRAW 公开样片集的 CC0 素材，短片由四张样片生成。界面图以演示工程实拍，文件名仅作示范。预览采用 sRGB，最终照片请在暗房中核对。
