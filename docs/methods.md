# 基于明度分区的电影色彩迁移

<p align="center"><strong>三档风格化与 RAW 照片适配</strong></p>
<p align="center">Cinematic Color Reverse Engine（CCRE，电影色彩逆向引擎）　·　0.1.0　·　2026 年 12 月</p>
<p align="center"><a href="CCRE-算法与验证.pdf">论文 PDF（10 页）</a>　·　<a href="equations.tex">LaTeX 公式源文件</a>　·　<a href="#paper-contents">目录</a>　·　<a href="#paper-terms">主要术语</a>　·　<a href="#results">实验结果</a>　·　<a href="#coast">样片对照</a>　·　<a href="#reproduce">复算与数据</a></p>

**摘要**　电影画面中，布景的固有色与跨镜头共有的偏色往往交织在一起。若直接迁移画面主色，照片容易偏向场景中某一物体的颜色。CCRE 在七个明度区间内分别估计近中性偏色与场景色，依据跨镜头的颜色一致性求解低、中、高三档 darktable 配方。两种电影配色与六张 RAW 照片组成 12 组配对。三档相对原编辑的平均颜色变化量依次为 1.220、2.172、3.235。在 24 次相邻档对照中，匹配全局彩度参数后，图像间颜色距离的中位数仍为 0.634。按照片显影结果调整配方后，超出预设明暗限制的结果由 3 个减至 0 个，但一组配对中低档的变化量超过了中档。

**关键词**　色彩迁移　·　Oklab　·　正则化最小二乘　·　RAW 显影　·　darktable

<a name="paper-contents"></a>

### 目录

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

### 主要术语

- **色彩迁移**（Color Transfer）　把参考画面的配色特征用于另一幅图像。
- **明度**（Lightness）　Oklab 的 L 分量，决定像素所属的明暗区间。
- **彩度**（Chroma）　颜色在 Oklab 空间中到中性轴的距离。
- **近中性偏色**（Near-Neutral Color Cast）　从接近灰色的像素估计的偏色方向和幅度。
- **色相集中度**（Hue Concentration）　衡量颜色集中在少数色相上的程度。
- **正则化最小二乘**（Regularized Least Squares）　在拟合目标偏色的同时，限制色轮的调节幅度。

<a name="paper-1"></a>

## 1　电影风格化与分色复现

### 1.1　成片颜色的两种解释

同一面红墙可以让多个镜头呈现相似的暖色。摄影者可能希望将这种暖色保留在照片里，但它也会干扰对后期调色的判断。光源、布景、相机响应和后期处理共同影响画面颜色，仅凭成片通常无法唯一确定调色参数。

经典统计色彩迁移方法匹配参考图与目标图的通道统计量<sup><a href="#ref-1">[1]</a></sup>。电影中的场景随时间变化，阴影和高光的偏色也可能不同。CCRE 按时间组和明度区间估计颜色分布，求出暗房可编辑的参数。计算在本机完成，无需语义识别或大模型。

**处理流程**　影片取样（按时间组汇总） → 区间测色（分开记录两类偏色） → 分档求解（阴影、高光与影调） → 照片验证（实测后接受或保留）

### 1.2　图像变化量与复现误差

风格化实验检验全局彩度能否单独解释三档之间的差异。分色复现实验则考察估计配方与已知配方的显影结果相差多远。对两幅已对齐的图像 X、Y，取 n 个对应位置在 Oklab 空间<sup><a href="#ref-2">[2]</a></sup> 中的平均欧氏距离，乘以 100，记为 D。

<p align="center"><a name="eq-01"></a><picture><source media="(max-width: 620px)" srcset="figures/narrow/eq-01.svg"><img src="figures/eq-01.svg" alt="式（1）　同位置像素在 Oklab 空间中的平均欧氏距离乘以 100"></picture></p>

> **指标解释**　原编辑指照片在应用配方前的暗房显影结果。以原编辑为参照，D 表示改动幅度。以已知配方的显影结果为参照，D 表示复现误差。两者都不评价照片的美感。

<a name="paper-2"></a>

## 2　影片取样与分区测色

CCRE 按片源色彩标签或用户指定的设置将画面转换到显示空间，并按取样时段分组。若用户选择一组相似色调，统计范围限于该组画面。记至少含一帧有效画面的时间组数为 G。

### 2.1　显示空间转换与有效帧筛选

对归一化 sRGB 通道 u 先做逆传递<sup><a href="#ref-3">[3]</a></sup>。两个固定矩阵将线性 RGB 映射到 Oklab<sup><a href="#ref-2">[2]</a></sup>，其间逐通道取立方根。L 表示明度，向量 v = (a, b) 表示色彩方向，C 是其长度。矩阵系数见[色彩转换实现](../src/color.rs)。

<p align="center"><a name="eq-02"></a><picture><source media="(max-width: 620px)" srcset="figures/narrow/eq-02.svg"><img src="figures/eq-02.svg" alt="式（2）　归一化 sRGB 通道的分段逆传递，分界值为 0.04045"></picture></p>

<p align="center"><a name="eq-03"></a><picture><source media="(max-width: 620px)" srcset="figures/narrow/eq-03.svg"><img src="figures/eq-03.svg" alt="式（3）　线性 RGB 到 Oklab 的矩阵变换与彩度"></picture></p>

若画面不含有效像素，平均明度 L 超出 [0.05, 0.98]，或明度跨度 S = <i>P</i><sub>95</sub> − <i>P</i><sub>05</sub> 小于 0.10，则剔除该帧。每帧记录平均彩度、跨度 S 和 C < 0.015 的像素占比。三项分别先在组内求均值，再将组均值排序，两端各去掉 ⌊G/10⌋ 项，得到全片统计 C̄、S̄、<i>N</i><sub>0</sub>。

### 2.2　近中性偏色与场景色的估计

把 0.20 ≤ L < 0.90 等分为七个区间，中心明度从 0.25 到 0.85。设一帧有 N 个有效像素，区间 i 含 <i>n</i><sub>i</sub> 个。将该帧折算为 14 400 个像素，区间计数四舍五入后记为 <i>m</i><sub>i</sub>。仅保留 <i>n</i><sub>i</sub> ≥ 16 且 <i>m</i><sub>i</sub> ≥ 32 的区间。分别取区间内 a、b 的中位数，将所得向量的长度限制在 0.065 以内，记为场景色 P。

把画面划为 4 × 3 块。为降低鲜艳物体对近中性偏色估计的影响，对每个像素按式（4）赋权。块 t 的有效质量 <i>M</i><sub>t</sub> 为该段权重之和乘 14 400/N，<i>v</i><sub>t</sub> 是相应的加权颜色均值。只使用 <i>M</i><sub>t</sub> ≥ 1 的块。

<p align="center"><a name="eq-04"></a><picture><source media="(max-width: 620px)" srcset="figures/narrow/eq-04.svg"><img src="figures/eq-04.svg" alt="式（4）　近中性像素权重和分块偏色的加权估计"></picture></p>

<i>Π</i><sub>r</sub> 把向量长度限制在 r 内，方向不变。分母中的 3 将弱证据向零收缩。若无可用块，改取中位数向量并限长 0.012。B 表征近中性区域的偏色，无法据此直接推断光源色温。

### 2.3　由覆盖面积和颜色离散度确定帧权重

设 <i>δ</i><sub>i</sub> 为段内像素到未限长中位数向量的距离中位数。小面积或颜色分散的区间在下式中权重较低。各组按该权重分别求 B 和 P 的均值。

<p align="center"><a name="eq-05"></a><picture><source media="(max-width: 620px)" srcset="figures/narrow/eq-05.svg"><img src="figures/eq-05.svg" alt="式（5）　由区间覆盖面积和颜色离散度确定的帧权重"></picture></p>

<a name="paper-3"></a>

## 3　跨镜头的颜色一致性与目标偏色

直接汇总像素会让重复帧较多的镜头占据更大权重。为减弱这一影响，先计算各时间组的颜色均值，再根据组间差异调整权重。以下推导暂略明度区间下标 i。

### 3.1　时间组加权与离群值抑制

记时间组 g 的场景色和近中性偏色为 <i>P</i><sub>g</sub>、<i>B</i><sub>g</sub>。该组的初始权重等于帧权重之和除以有效帧数。按此权重求出场景色均值，再迭代两轮。每一轮都以初始权重为基准，降低与上一轮均值偏离较大的组的权重。

<p align="center"><a name="eq-06"></a><picture><source media="(max-width: 620px)" srcset="figures/narrow/eq-06.svg"><img src="figures/eq-06.svg" alt="式（6）　按场景色偏差迭代更新的时间组权重"></picture></p>

最后一轮权重 <i>W</i><sub>g</sub> 同时用于计算两个加权均值 <i>B</i><sub>i</sub>、<i>P</i><sub>i</sub>。定义覆盖权重 <i>z</i><sub>i</sub> 和方向一致度 <i>A</i><sub>i</sub>。不同镜头颜色相反时，向量和会抵消，<i>A</i><sub>i</sub> 随之减小。若该段没有观测，求解时跳过此段。

<p align="center"><a name="eq-07"></a><picture><source media="(max-width: 620px)" srcset="figures/narrow/eq-07.svg"><img src="figures/eq-07.svg" alt="式（7）　覆盖权重和跨组色彩方向一致度"></picture></p>

### 3.2　色相集中度及其对场景色权重的影响

将非中性像素按色相分入 12 个区间。每帧用全部有效像素数归一化，先在组内平均。沿色相环用 [1, 2, 1]/4 平滑，跨组累加后归一化，得到 h。单个色相经平滑后占比为 1/4、1/2、1/4，平方和是 3/8。均匀色相的平方和是 1/12。

<p align="center"><a name="eq-08"></a><picture><source media="(max-width: 620px)" srcset="figures/narrow/eq-08.svg"><img src="figures/eq-08.svg" alt="式（8）　将色相分布平方和归一化并限制到 0 至 1 的色相集中度"></picture></p>

若没有有效色相，令 H = 0。H 越大，场景色在目标偏色中的权重越低。这减弱了大面积红墙或草地对整幅照片的影响，也可能削弱创作者有意营造的单色效果。

### 3.3　各明度区间的目标偏色

对档位 k，定义场景色占比 u、幅度 s 和各区间的一致度因子 <i>T</i><sub>i</sub>。参数见表 1。组数少时缩小整体幅度，方向一致度低时减小场景色的权重，同时保留部分近中性偏色。

<p align="center"><a name="eq-09"></a><picture><source media="(max-width: 620px)" srcset="figures/narrow/eq-09.svg"><img src="figures/eq-09.svg" alt="式（9）　三档的场景色占比、幅度及一致度因子"></picture></p>

<p align="center"><a name="eq-10"></a><picture><source media="(max-width: 620px)" srcset="figures/narrow/eq-10.svg"><img src="figures/eq-10.svg" alt="式（10）　融合场景色与近中性偏色的目标向量"></picture></p>

> **色相集中的影响**　当 H 从 0 变成 1，高档的场景色占比由 74% 降至 40.7%。该比例只取决于影片统计，与待处理照片无关。

<a name="paper-4"></a>

## 4　三档风格化的参数求解

用四维向量 p = (<i>x</i><sub>s</sub>, <i>y</i><sub>s</sub>, <i>x</i><sub>h</sub>, <i>y</i><sub>h</sub>) 表示阴影、高光两个色轮。每个色轮的强度与色相角分别对应向量的长度与方向。对每个明度区间，CCRE 用 darktable 5.8.0 实测的 2 × 4 局部响应矩阵 <i>R</i><sub>i</sub>，预测中性灰在 a、b 上的偏移。

### 4.1　阴影与高光色轮的正则化估计

<p align="center"><strong>表 1　三档配方的目标偏色、拟合权重与正则化参数</strong></p>

<p align="center"><img src="figures/table-1.svg" alt="表 1　低中高三档的场景色占比、幅度、一致度指数、覆盖指数、正则项与单端上限。数值见复算段落的 CSV。"></p>

区间 i 的拟合权重 <i>ω</i><sub>i</sub> 等于 <i>z</i><sub>i</sub> 的 <i>β</i><sub>k</sub> 次方。将正则项乘以总权重，避免有效区间减少时正则项的相对影响随之增大。

<p align="center"><a name="eq-11"></a><picture><source media="(max-width: 620px)" srcset="figures/narrow/eq-11.svg"><img src="figures/eq-11.svg" alt="式（11）　阴影、高光色轮正则化加权最小二乘的目标函数"></picture></p>

<p align="center"><a name="eq-12"></a><picture><source media="(max-width: 620px)" srcset="figures/narrow/eq-12.svg"><img src="figures/eq-12.svg" alt="式（12）　求解四个色轮参数的正规方程"></picture></p>

求解上述四元线性方程组后，分别以最暗和最亮的三个区间估计阴影与高光的覆盖程度。每端向量的长度上限为 <i>r</i><sub>k</sub> × min(1, max √<i>z</i><sub>i</sub> / 0.27)。某端缺少观测时，该端强度为零。若总权重接近零，两端均取零向量。最终以向量长度和 atan2 分别计算强度与色相。

### 4.2　全局彩度与对比度的计算

q 表示经色相集中度和中性像素比例校正的对数彩度比。全局彩度 g 和对比度 c 保留三位小数，参数值 0.10 在界面上显示为 10%。

<p align="center"><a name="eq-13"></a><picture><source media="(max-width: 620px)" srcset="figures/narrow/eq-13.svg"><img src="figures/eq-13.svg" alt="式（13）　考虑色相集中度与中性像素比例的对数彩度比"></picture></p>

<p align="center"><a name="eq-14"></a><picture><source media="(max-width: 620px)" srcset="figures/narrow/eq-14.svg"><img src="figures/eq-14.svg" alt="式（14）　全局彩度与对比度的双曲正切映射"></picture></p>

低、中、高三档依次取 <i>b</i><sub>k</sub> = (0.065, 0.135, 0.22)。q 为负时，<i>a</i><sub>k</sub> 依次为 0.32、0.64、1.00，否则依次为 0.11、0.23、0.38。在相同档位下，降低彩度的幅度上限大于提高彩度的幅度上限。

> **测量值与设计参数**　<i>R</i><sub>i</sub> 来自实测。表 1 的系数、彩度基准 0.035 和跨度基准 0.55 均由设计者选定。高档提高了覆盖较少的区间的相对权重，因而也可能改变色轮方向。

<a name="paper-5"></a>

## 5　依据显影结果调整照片配方

对本就偏暖的照片施加暖色配方，可能加重偏色。“按照片调整 · Beta”以原编辑为基准，通过多次显影估计照片对参数变化的响应。下文将适配前的分档配方称为原档。用户可比较显影结果，自行决定是否采用调整。

### 5.1　根据原编辑的偏色修正目标值

设 α 为 0 到 1 之间的配方混合比例，f = α × (0.24, 0.50, 0.78)ₖ。按式（4）对照片中各明度区间的像素直接加权，求得近中性偏色 <i>b</i><sub>i</sub>，分母下限为 1。将限幅后的色轮参数代入 <i>d</i><sub>i</sub> = <i>R</i><sub>i</sub>p，可得目标偏色 <i>t</i><sub>i</sub>。

<p align="center"><a name="eq-15"></a><picture><source media="(max-width: 620px)" srcset="figures/narrow/eq-15.svg"><img src="figures/eq-15.svg" alt="式（15）　根据原编辑偏色和档位参数调整目标偏色"></picture></p>

<i>d</i><sub>i</sub> 为零时，目标保留该区间原有的偏色。<i>d</i><sub>i</sub> 的模越大，原有偏色的权重越低。目标彩度和明度跨度分别按比例 f 在原编辑与影片统计值之间插值，目标平均明度取原编辑的平均明度。

### 5.2　有限差分与有界最小二乘估计

设照片的像素数为 N。区间权重 <i>W</i><sub>i</sub> = min(1, ∑ <i>k</i><sub>j</sub> / (0.015N)) × √<i>z</i><sub>i</sub>，求和只包含区间 i 内的像素。令 Z = max(1, ∑<i>W</i><sub>i</sub>)。Δ 表示候选显影的实测值与目标值之差，<i>b̂</i><sub>i</sub> 表示候选图像的近中性偏色。各项差值经加权后构成残差向量 r。

<p align="center"><a name="eq-16"></a><picture><source media="(max-width: 620px)" srcset="figures/narrow/eq-16.svg"><img src="figures/eq-16.svg" alt="式（16）　由彩度、跨度、平均明度和区间偏色组成的残差向量"></picture></p>

在长边 480 像素的预览中，先测量原档的残差 <i>r</i><sub>0</sub>，再施加最多六次单方向扰动。对每个启用的色轮，分别沿当前方向及其垂直方向扰动，另测全局彩度与对比度的响应。以各次扰动引起的残差变化为列组成矩阵 J，以扰动步长为单位求解增量 x。

<p align="center"><a name="eq-17"></a><picture><source media="(max-width: 620px)" srcset="figures/narrow/eq-17.svg"><img src="figures/eq-17.svg" alt="式（17）　带边界和正则项的有限差分最小二乘增量"></picture></p>

若原编辑的明度跨度低于 0.025 或起始残差范数低于 0.003，则保留原档。否则按坐标下降法迭代，最多 14 轮，单轮最大位移小于 0.001 时停止。若增量范数低于 0.01，则不再试算。其余情况下，在当前预览分辨率下分别检验完整增量和一半增量。

### 5.3　候选配方的接受条件

候选的残差范数相对原档须下降超过 0.001。与原编辑相比，平均明度变化的绝对值不得超过 0.045，近黑和亮端近截断的面积占比增幅均不得超过 0.3 个百分点。对 8 位 RGB，最大通道值 ≤ 2 计近黑，≥ 254 计亮端近截断。合格候选中选择残差范数更小者。

> **适配的保护范围**　若两个候选均未通过，程序保留原档。原档本身仍可能超限。高亮衣物、人物肤色和有意保留的特殊光线仍需人工判断。

<a name="paper-6"></a>

## 6　已知分色的复现实验

为获得可核对的参考值，实验在画面副本上施加已知的阴影与高光分色。单片估计只接收处理后的画面。将估计配方和已知配方分别应用于独立色彩图版，按式（1）在 32 × 32 个色块中心计算复现误差。未给出建议的观测沿用原编辑，仍计入平均误差。

### 6.1　单片估计与同源拟合的输入条件

**共同分色**根据不同图块中颜色随明度的变化估计共有偏色。该方法在两种局部照明约束下分别回归，再依次剔除各时间组以检查估计的稳定性。可用组不足四个时不输出共同分色。**色调参考**还利用局部亮度梯度与颜色变化，校正阴影和高光互相牵引的问题。不同构图较少时沿用 R16 的保守估计，构图数量充足时采用 R22。**画面取色**直接拟合画面颜色，保留更多场景本身的偏色。

**同源拟合**要求处理前后的画面严格对齐。先核对 16 × 9 网格亮度结构，最多取 1 120 对样本，用 17³ sRGB 响应表近似两区分色，按残差降权，做至多四次有限差分更新。配准不合格或改善不足时拒绝替换。表中仅比较单片估计方法。

### 6.2　三种单片估计方法的复现误差

从已用于开发的九个影片来源各取九个新时间组，每组四帧。九个来源与 37 种处理构成 333 个条件。每个条件均保留原照明和模拟局部彩光两个版本。每个版本分别测量未经压缩、缩至宽 320 像素的画面，以及经 H.264 再压缩、缩至宽 160 像素的画面。每种方法共得到 1 332 次相关观测。

<p align="center"><strong>表 2　已知两区分色的图版误差及相对原编辑的变化</strong></p>

<p align="center"><img src="figures/table-2.svg" alt="表 2　以原编辑为参照，比较共同分色、色调参考与画面取色的误差和变化次数。数值见复算段落的 CSV。"></p>

误差减小或增大超过 0.000001 时，分别计为改善或变差。末列为变差的子集。各次观测等权，误差见式（1）。

与原编辑相比，色调参考的平均误差从 1.3620 降至 1.0285，但有 122 次观测的误差增大。增幅超过 0.5 的 12 次均来自只改变阴影的条件。共同分色的误差仅在 6 次观测中增大，同时有 1 131 次未给出建议。比较变差次数时，还应考虑各方法给出建议的频率。

> **适用范围**　这些片段来自已有影片，且参与了版本选择。该实验衡量的是已知分色的复现误差，无法据此判定三档风格化配方的审美优劣。

<a name="results"></a>

<a name="paper-7"></a>

## 7　全局彩度无法单独解释档位差异

每部影片或剧集等分为 12 个时间组，每组抽取四帧，排除黑边。十个来源共抽取 480 帧，115 个时间组的 456 帧符合条件。30 份配方均通过参数检查。按 √<i>z</i><sub>i</sub> 加权计算各区间预测偏移的均方根，十个来源的结果均逐档增加。

### 7.1　等比例缩放未能复现高档色轮参数

将阴影与高光色轮的直角坐标合并成四维向量，低档与高档分别记为 <i>p</i><sub>L</sub> 和 <i>p</i><sub>H</sub>。若高档与低档成比例，按最佳倍数 k* 缩放后，残差 ε 应为零。十个来源的 ε 均大于零，范围为 0.00422 至 0.01977。

<p align="center"><a name="eq-18"></a><picture><source media="(max-width: 620px)" srcset="figures/narrow/eq-18.svg"><img src="figures/eq-18.svg" alt="式（18）　高档色轮向低档色轮方向投影的最佳倍数及残差"></picture></p>

### 7.2　匹配全局彩度参数后仍有图像差异

将其中平均彩度最高与最低的两部作品分别与六张 RAW 照片配对，每档共 12 组。照片涵盖人像、逆光、草坡、偏暖树林、蓝光水母和高调海滩。实验使用 darktable 5.8.0 在 CPU 上显影，长边为 960 像素，混合比例为 100%。

<p align="center"><img src="figures/plot.svg" alt="图 1　低、中、高档的平均变化量。原档分别为 1.220、2.172、3.235，按照片调整后分别为 2.190、3.264、4.138。"></p>

<p align="center"><strong>图 1　</strong>三档配方相对原编辑的平均颜色变化量 <i>D</i></p>

先对图内像素取均值，再对 12 组配对等权平均。<i>D</i> 越大，改动越大。

对相邻两档，保留较低档的色轮和对比度，仅将全局彩度参数替换为较高档的值，生成对照图。对照图与实际较高档显影结果之间的 D 在 24 次测量中介于 0.263 与 1.263 之间，中位数为 0.634。两者的差异无法仅由全局彩度参数解释。该对照不能单独量化色轮与对比度各自的贡献。

### 7.3　适配后超限次数减少，一组配对出现档位次序反转

在 36 次适配中，35 次接受新配方，1 次保留原档。至少一项指标超限的结果由 3 个降至 0 个。偏暖树林照片在高档下的亮端近截断面积占比相对原编辑的增幅由 4.488 个百分点降至 0。适配前，12 组配对的 D 均逐档增加，适配后有 11 组保持这一次序。低彩度影片与高调海滩照片配对时，低、中、高档的 D 分别为 0.922、0.875、1.352。

> **目标偏色与变化量**　适配以减小目标残差为准。若原编辑与电影的偏色方向相反，达到目标可能需要对原编辑作更大幅度的调整。

<a name="paper-8"></a>

## 8　海岸照片与双色块的分档对照

<a name="coast"></a>

### 8.1　海岸照片的冷暖变化

在同一张海岸照片上，低档保留了海面与草地原有的冷暖关系。中档下，前景草丛和小径的受光面略微转暖。高档下，草丛的黄褐色更明显，远处海面仍偏冷。

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="figures/coast-dark.png">
    <img src="figures/coast.png" width="850" alt="海岸照片的四幅等尺寸预览。左上为原编辑，右上为低档，左下为中档，右下为高档。随档位升高，受光草地逐渐转暖，远处海面仍偏冷">
  </picture>
</p>

<p align="center"><strong>图 2　</strong>同一张海岸照片在原编辑和三档配方下的暗房预览</p>

<p align="center">查看单张原图　<a href="manual/base.png">原编辑</a>　·　<a href="manual/grade0.png">低档</a>　·　<a href="manual/grade1.png">中档</a>　·　<a href="manual/grade2.png">高档</a></p>

照片与 24 秒演示片所用的四张样片均来自公开的 CC0 素材<sup><a href="#ref-4">[4]</a></sup>。本例未计入图 1。

### 8.2　双色块的明暗分色与全局彩度

将 64 × 32 像素的画面均分为上下两个色块，Oklab 坐标依次为 (0.25, 0, 0.02) 和 (0.85, 0, −0.02)。转换为 16 位显示 RGB 后，用发布源码的测色函数计算各档参数。

<p align="center"><strong>表 3　双色块输入下的预测偏移与模块参数</strong></p>

<p align="center"><img src="figures/table-3.svg" alt="表 3　双色块输入在三个档位下的暗部与亮部预测偏移、全局彩度和对比度。数值见复算段落的 CSV。"></p>

随档位升高，模型预测的中性灰在暗部向黄偏移、在亮部向蓝偏移，偏移幅度均增大，而全局彩度参数逐档降低。按式（18）计算，最佳倍数为 3.075297，残差为 0.001991。

<a name="paper-9"></a>

## 9　讨论与结论

### 9.1　样本选择与推断范围

在十个影片来源中，只有一个来源生成的配方提高了全局彩度，所有配方都降低了对比度。图 1 因而未覆盖提高对比度的情况。三个来源出现色彩标签异常提示，杜比视界素材还涉及两种色彩解释方式。输入信号、色彩管理或解码方式的差异都可能改变结果。

实验有意选择彩度处于两端的影片和六张特定场景的照片。同一张照片多次参与比较，观测之间存在相关性，因而这里只报告描述性统计。实验未进行人工盲评或大范围跨片源留出验证，也未逐项检验所有超参数的贡献。混合光照下的偏色、人物肤色和局部高彩度物体仍需逐图判断。

<a name="reproduce"></a>

### 9.2　复算方法与数据可用性

表 3 的输入由程序生成，无需影片、图库或照片。复算时，前三行输出依次对应低、中、高档，最后一行给出式（18）的最佳倍数 3.075297 和残差 0.001991。

**公开数据**　[表 1　分档参数](data/table-1.csv)　·　[表 2　复现误差](data/table-2.csv)　·　[表 3　双色块结果](data/table-3.csv)　·　[图 1　变化量](data/plot.csv)

<details>
<summary><strong>复算表 3 的命令与源码索引</strong></summary>

按仓库说明准备 Windows x64 构建环境，在源码根目录运行以下测试。`--nocapture` 会把各档参数和拟合残差打印在终端里。

```shell
cargo test --locked --release --lib paper::two_patch_example -- --nocapture
```

- [双色块输入与输出](../src/paper.rs)　·　[分区测色](../src/color.rs)　·　[三档求解](../src/model/style.rs)　·　[响应矩阵](../src/response.rs)
- [按照片调整](../ui/style.js)　·　[空间分色](../src/model/spatial.rs)　·　[色调参考](../src/model/reference.rs)
- [同源拟合](../src/model/inverse.rs)　·　[样式与 LUT 输出](../src/lut.rs)

</details>

表 2 和图 1 分别汇总自既有受控实验和显影记录。公开源码沿用了测量时的三档求解与照片适配算法。本次重新编译后未完整重复历史实验。原始影片、研究照片、工程与逐项测量记录未公开，读者可依照相同的取样和对照方法在自有素材上重复实验。

### 9.3　结论

CCRE 将不同明度区间的电影配色转换为阴影与高光色轮、全局彩度和对比度。三档分别调整目标偏色的构成、区间权重与色轮上限。在本组照片上，匹配全局彩度参数后，档位之间仍有可测的颜色差异。照片适配减少了超限次数，也可能改变原有的档位顺序。摄影者可在暗房中继续调整各项参数，并根据实际显影结果决定取舍。

### 参考文献与示例来源

<a name="ref-1"></a>

[1] Reinhard E, Ashikhmin M, Gooch B, Shirley P. [Color Transfer between Images](https://doi.org/10.1109/38.946629). IEEE Computer Graphics and Applications, 2001, 21, 34–41.

<a name="ref-2"></a>

[2] Ottosson B. [A perceptual color space for image processing](https://bottosson.github.io/posts/oklab/). 2020. Oklab 定义与变换矩阵。

<a name="ref-3"></a>

[3] W3C. [CSS Color Module Level 4](https://www.w3.org/TR/css-color-4/#color-conversion-code). sRGB 传递函数及颜色转换示例。

<a name="ref-4"></a>

[4] RevelRAW. [Sample RAW Files](https://github.com/tellodaniel/revelraw-sample-raw-files). 图 2 和使用手册选取其中的 CC0 样片。
