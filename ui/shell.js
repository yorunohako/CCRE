import {icon,btn,$} from './icons.js'
const tab=(panel,key,name,active=false)=>`<button class="tab${active?' active':''}" data-tab="${panel}:${key}">${name}</button>`
const more=where=>btn('menu-'+where,'面板菜单','menu',15,'more')
const pair=(name,title,symbol=name)=>btn(name,title,symbol,17)
const divider='<i class="divider"></i>'
function monitor(){
  return `<div id="srcView" class="monitor">
    <div class="stage" id="srcStage">
      <div class="surface" id="srcSurface">
        <canvas id="srcCanvas"></canvas>
        <div role="slider" id="wipeKnob" aria-valuemin="0" aria-valuemax="100" tabindex="0" hidden></div>
        <div id="roi" hidden><span>取样区</span></div>
      </div>
      <div class="corner" id="srcTag" hidden></div>
      <div class="empty" id="srcEmpty">
        <button data-action="import" class="dropBtn">${icon('import',28)}<b>导入视频</b><small>或将素材拖到这里</small></button>
        <button class="textButton" data-action="open">打开已有工程…</button>
      </div>
      <div class="empty" id="photoEmpty" hidden>
        ${icon('photo',32)}
        <b id="photoTitle">联动 darktable 暗房</b>
        <span id="photoHint">在暗房打开照片，CCRE 会跟随当前版本。</span>
        <button class="outline" id="connect" data-action="connect">启动 darktable 并连接</button>
      </div>
      <div class="busy" hidden>正在读取…</div>
      <div id="renderState" hidden></div>
    </div>
    <div class="monitorTools">
      <div class="monitorMeta">
        <input aria-label="源时间码" class="time position" id="srcTc" spellcheck="false" value="00:00:00:00" title="输入 HH:MM:SS:FF 或秒数，按 Enter 定位">
        <span id="photoName" hidden></span>
        <select class="flat zoom" id="srcZoom" title="显示缩放"><option value="1">适合</option><option value="1.5">150%</option><option value="2">200%</option><option value="4">400%</option></select>
        <span class="spring monitorStatus" id="srcRead"></span>${pair('picker','读取像素颜色  D')}
        <select class="flat" id="quality" title="播放预览宽度上限"><option value="640">640 px</option><option value="960" selected>960 px</option><option value="1600">1600 px</option></select>
        <span class="time duration" id="srcDuration" title="当前范围时长">00:00:00:00</span>
        <span class="time" id="photoTiming" hidden></span>
      </div>
      <div id="filmTools">
        <canvas class="miniruler" id="srcRuler" title="拖动播放头或入出点"></canvas>
        <div class="transport">
          ${pair('marker','添加标记  M')+pair('markIn','标记入点  I')+pair('markOut','标记出点  O')+pair('shot','逐帧定位当前镜头  X · 先查前后各 30 秒，未找到时原位再按 X 扩展至 2 分钟','range')+divider}
          ${pair('gotoIn','转到入点  Shift+I')+pair('prev','上一帧  ←')+pair('play','播放 / 暂停  空格')+pair('next','下一帧  →')+pair('gotoOut','转到出点  Shift+O')}
          ${divider+pair('loop','循环播放选区')+pair('addClip','保存选段  Ctrl+Enter')+pair('crop','框选取样区域  R')+divider+pair('pin','固定当前帧与分析记录  P')+pair('compare','切换当前与固定帧  Q')+pair('photo','切换至 darktable  F')+pair('menu-view','监视器设置','wrench')}
        </div>
      </div>
      <div id="photoTools" class="row" hidden>
        <button data-action="sourcePage" title="回到电影原画  F">${icon('film',16)} 电影</button>
        <button data-action="baseline" id="before" title="切换到当前暗房版本，保留原有编辑">${icon('bypass',16)} 原编辑</button>
        <button data-action="wipe" id="wipe" aria-controls="wipeKnob" disabled>拉帘对比</button>
        <span class="divider"></span>
        <select id="photoQuality" class="flat" title="照片预览长边"><option value="960">960 px</option><option value="1440">1440 px</option><option value="1920">1920 px</option></select>
        <select id="photoGPU" class="flat" title="CPU 适合快速拖动。OpenCL 适合大图，首次初始化可能需要约一分钟"><option value="cpu">CPU · 快速</option><option value="auto">OpenCL</option></select>
        ${btn('sync','重新读取暗房照片与已有编辑','reset',16)}
        <button class="textButton" data-action="disconnect">断开</button>
        <span class="spring"></span>
        <button class="primary" data-action="applyPhoto" id="applyPhoto">创建暗房版本…</button>
      </div>
    </div>
  </div>`
}
const fold=(id,title,body,opened=true)=>`<section class="fold ${opened?'open':''}" id="${id}">
   <button class="foldTitle" data-fold="${id}">${icon('right',13)}<strong>${title}</strong><span class="spring"></span><small></small></button>
   <div class="foldBody">${body}</div></section>`
const wheel=(which,title)=>`<div class="wheel">
  <div class="wheelHead"><button id="enable${which}" data-action="enable-${which}" class="wheelEye" aria-label="${title}分色" aria-pressed="true">${icon('eye',15)}</button>
  <button title="重置${title} · 也可以双击色轮" data-action="zero-${which}" class="wheelLabel">${title}</button></div>
  <div class="disk" data-wheel="${which}" tabindex="0" role="slider" aria-label="${title}色相和强度"><canvas></canvas><div class="cross"></div></div>
  <div class="wheelNumbers"><label><input id="hue${which}" type="number" min="0" max="360" step="1" title="色相，度" aria-label="${title}色相">°</label>
  <input id="amount${which}" class="amount" type="number" min="0" max="0.08" step="0.001" title="darktable 色度强度" aria-label="${title}强度"></div>
</div>`
const sourceSettings=`<div id="inputNotice" class="hint" hidden></div>
   <label>输入色彩空间<select id="profile"><option value="unknown">请指定…</option><option value="dv5" disabled>DV 5 · RPU</option><option value="sdr">SDR · Rec.709</option><option value="pq">HDR · BT.2020 PQ</option><option value="hlg">HDR · BT.2020 HLG</option><option value="601">SDR · BT.601 NTSC</option><option value="pal">SDR · BT.601 PAL</option></select></label>
   <label>信号范围<select id="signal"><option value="unknown">请指定…</option><option value="limited">限幅</option><option value="full">全范围</option></select></label>
   <label>视频解码<select id="acceleration"><option value="gpu">自动 · GPU</option><option value="cpu">仅 CPU</option></select></label>
   <div class="hint" id="sourceInfo"></div>`
const sampling=`<label>分析范围<select id="scope"><option value="range">入点至出点</option><option value="frame">当前帧</option><option value="clips">已选片段</option><option value="full">整部影片</option></select></label>
  <label class="modeField">采样方式<select id="mode"><option value="dense">连续扫描</option><option value="survey">等时分组 · 每组 4 帧</option><option value="sparse">等时抽帧</option></select></label>
  <label id="frequency">采样密度<select id="freq"><option value="0">每一帧</option><option value="0.125">每秒 8 帧</option><option value="0.25">每秒 4 帧</option><option value="0.5" selected>每秒 2 帧</option><option value="1">每秒 1 帧</option><option value="2">每 2 秒 1 帧</option></select></label>
  <label id="spacing" hidden>间隔上限<span><input id="interval" type="number" min="1" max="86400" step="1" value="60"> 秒</span></label>
  <div class="ticks"><label><input id="bars" type="checkbox" checked> 排除黑边</label><label><input id="detail" type="checkbox"> 精细采样</label></div>
  <div class="row" id="areaRow"><button class="textButton" data-action="crop">${icon('crop',15)} <span id="areaName">全画面</span></button><span class="spring"></span>${btn('clearArea','恢复全画面','reset',15)}</div>`
const filmStyle=`<div class="styleSourceRow">
    <select id="styleSource" aria-label="风格来源" disabled><option value="-1">整个选区</option></select>
    <button id="fitStyle" data-action="fitStyle" disabled>按照片调整 · Beta</button>
  </div>
  <div class="styleLevels" role="group" aria-label="电影风格化强度">
    <button data-action="style-0" aria-pressed="false" disabled title="优先采用多组画面共有的偏色">低</button>
    <button data-action="style-1" aria-pressed="false" disabled title="兼顾环境光和场景配色">中</button>
    <button data-action="style-2" aria-pressed="false" disabled title="更多保留场景色和不同明暗区间的色彩变化">高</button>
  </div>
  <div id="styleBands" hidden aria-label="七个明度区间的预计偏色" title="由暗到亮的中性灰预计偏色，仅示意分色方向"></div>
  <div id="styleHint" class="hint"></div>
  <div id="styleInfo" class="hint" role="status" hidden></div>`
const controls=`<div class="methodGrid">
  <button data-action="reference" id="referenceBtn" title="从不同亮度与纹理提取温和的色调参考，可用于单帧">色调参考</button><button data-action="shared" id="sharedBtn" title="仅采用多组不同画面都支持的分色">共同分色</button><button data-action="direct" id="directBtn" title="直接拟合画面颜色，保留灯光与物体本色的影响">画面取色</button><button data-action="delta" id="deltaBtn" title="按 P 固定分析过的参考版本，再分析同一画面的另一个版本">同源拟合</button>
  </div><div id="gradeHint" class="hint"></div>
  <div class="wheels">${wheel(0,'阴影')+wheel(1,'高光')}</div>
  <div class="blend"><select id="blendMode" class="flat" aria-label="配方减量方式" title="混合控制暗房图层不透明度，强度按比例缩放参数"><option value="opacity">混合</option><option value="amount">强度</option></select><input type="range" id="mix" min="0" max="100" value="100" aria-label="配方强度"><output id="mixRead">100%</output>${btn('zero','复位配方','reset',16)}</div>
  <div id="linkRow" class="row">
    <button data-action="photo" class="textButton" title="切换电影原画与暗房预览  F"><i id="indicator"></i><span id="photoLink">darktable 联动</span></button>
    <small id="linkKey">F</small><span class="spring"></span><button class="textButton" id="saveClipRecipe" data-action="storeRecipe" title="将色轮、影调与混合设置存到所选片段 · 可撤销" hidden>存入选段</button>
  </div>`

const toneSetting=(index,title,bound)=>`<div class="tonalControl">
  <button class="toneLabel" data-action="reset-tone-${index}" title="双击滑块或点击此处复位">${title}</button>
  <input type="range" min="-${bound}" max="${bound}" step="0.1" value="0" id="toneBar${index}" aria-label="${title}百分比">
  <label><input type="number" step="0.1" id="toneValue${index}" min="-${bound}" max="${bound}" value="0" aria-label="${title}数值">%</label></div>`
const photoBalance=`${toneSetting(0,'全局彩度',100)+toneSetting(1,'对比度',50)}
  <div class="targetOptions">
    <select id="balanceSource" aria-label="匹配目标" title="匹配已分析选区，或某一组相似画面" disabled><option>分析选区</option></select>
    <button id="fitTone" data-action="fitTone" disabled>按照片试配</button>
  </div>
  <div id="goalRead" class="hint"></div>
  <div id="fitInfo" class="hint" role="status"></div>`

export function shell(){
  $('#workspace').innerHTML=`
  <header>
    <nav id="menus" aria-label="菜单"><button id="brand" data-action="about" title="关于 CCRE"><img src="filmcurve.ico" alt="CCRE"></button>${['文件','编辑','取样','播放','标记','视图','帮助'].map((label,i)=>`<button data-action="menu-main${i}">${label}</button>`).join('')}
      <span class="spring"></span><span id="projectTitle">未命名项目</span>
      ${divider}<button data-action="import">导入影片</button><button data-action="save">保存工程</button>
    </nav>
  </header>
  <div id="desk">
    <div id="left">
      <section class="panel" id="source" data-panel="source">
        <div class="tabs">
          ${tab('source','view','电影',true)+tab('source','ref','固定帧')+tab('source','photo','darktable')+tab('source','scopes','示波器')+tab('source','report','色彩分析')+tab('source','data','元数据')+more('source')}
        </div>
        ${monitor()}
        <div id="scopePage" class="subview" hidden><div class="row"><select class="flat" id="scopeKind"><option value="all">波形 + 矢量</option><option value="wave">波形 · 亮度</option><option value="rgb">RGB 分量</option><option value="vector">矢量示波器</option><option value="hist">RGB 直方图</option></select><span class="spring"></span><select class="flat" id="scopeInput"><option value="source">电影原画</option><option value="ref">固定帧</option><option value="photo">暗房照片</option></select></div><canvas id="scopes"></canvas></div>
        <div id="metadata" class="subview scroll" hidden></div>
        <div class="subview scroll" id="largeReport" hidden></div>
      </section>
      <div class="splitter horiz" data-split="row"></div>
      <div id="lower">
        <section class="panel" id="bin" data-panel="bin">
          <div class="tabs">${tab('bin','project','项目',true)+tab('bin','clips','选段')+tab('bin','marks','标记')+tab('bin','pairs','对照')+more('bin')}</div>
          <div id="binHead" class="row">${icon('folder',16)}<span id="binTitle"></span><span class="spring"></span><small id="binCount"></small></div>
          <div id="search"><span>${icon('search',14)}<input type="search" id="filter" placeholder="" aria-label="筛选"></span>${btn('import','导入素材  Ctrl+I','import',16)}</div>
          <div class="scroll" id="items"></div>
          <div class="foot row">${btn('binList','列表视图','list')+btn('binGrid','图标视图','grid')}<input type="range" id="tileSize" min="88" max="245" value="128" aria-label="缩略图大小"><span class="spring"></span>${btn('addClip','另存为选段','addClip')+btn('marker','添加标记','marker')+btn('remove','从项目中移除所选项目','remove')}</div>
        </section>
        <div class="splitter vert" data-split="bin"></div>
        <section class="panel active" id="sequence" data-panel="sequence">
          <div class="tabs">${icon('video',15)+tab('sequence','timeline','取样范围',true)+tab('sequence','frames','色调与代表帧')+more('sequence')}</div>
          <div id="timeline">
            <div class="row" id="timelineTop">
              <input id="timelineTc" class="time position" aria-label="影片时间码" title="输入时间码或秒数" value="00:00:00:00">
              ${btn('clearMarks','清除入出点  Ctrl+Shift+X','reset',16)}
              <button class="spring" id="rangeNote" data-action="editRange" aria-label="精确选段"></button>
              ${btn('fit','显示整部影片  \\','fit')+btn('zoomRange','缩放至选区','range')}
            </div>
            <div id="trackWrap"><canvas id="tracks"></canvas></div>
            <div id="timeScroll">${btn('minus','缩小  −','minus',13)}<div id="timeBar"><div id="handle"><i></i><i></i></div></div>${btn('plus','放大  +','plus',13)}</div>
          </div>
          <div id="representatives" class="subview scroll" hidden></div>
        </section>
      </div>
    </div>
    <div class="splitter vert" data-split="right"></div>
    <section class="panel" id="inspector" data-panel="inspector">
      <div class="tabs">${tab('inspector','color','CCRE 颜色',true)+tab('inspector','evidence','测量依据')+more('inspector')}</div>
      <div class="inspectHead row"><span class="cutText" id="inspectName">未选择素材</span><span class="spring"></span>${btn('undo','撤销  Ctrl+Z','undo',15)+btn('redo','重做  Ctrl+Shift+Z','redo',15)}</div>
      <div id="colorPage" class="scroll">
      ${fold('sourceFold','输入色彩',sourceSettings,false)+fold('sampleFold','取样设置',sampling)+fold('styleFold','电影风格化',filmStyle)+fold('wheelsFold','色轮与匹配',controls)+fold('toneFold','照片影调',photoBalance)+fold('paletteFold','主色与强调色','<div id="swatches"></div>',false)+fold('curveFold','明度与偏色','<div id="curveSmall"></div>',false)}
      </div>
      <div id="evidence" class="scroll" hidden></div>
      <div class="actions"><div class="row" id="planText"></div>
        <div class="progress" hidden><i></i></div>
        <div class="row"><button data-action="analyze" id="run" class="primary">分析选区</button><button data-action="export" class="outline">导出…</button></div>
      </div>
    </section>
  </div>
  <footer>${icon('info',13)}<span id="status">就绪</span><span class="spring"></span><span id="pipeline"></span><span class="divider"></span><span id="engine">CPU</span></footer>
  <div id="dropMask" hidden><span>拖入视频或 CCRE 工程</span></div>`
}
