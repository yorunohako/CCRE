import {$,$$,color,hex,pct,esc,nfmt,tc,clamp} from './icons.js'
import {fitCanvas} from './graphics.js'
export const reasons={
  ok:'多个时间组的分色方向相近。成片已有的光色也会影响结果。',
  shadow:'仅暗部有足够依据，建议保留照片原有高光。',
  small:'取样框过小。扩大范围后再试，或使用画面取色。',
  empty:'明度跨度不足，无法分离暗部和高光。',
  few:'共同分色需要至少 4 组不同画面。可扩大选区，或多选几个镜头。',
  repeat:'画面过于相似。请多选几组不同构图或光线的镜头。',
  material:'亮度范围与纹理测量不足以支持共同分色。可增加不同光线的镜头。',
  sensitive:'排除个别镜头后，高光变化过大。请增加不同构图的片段。',
  uncertain:'难以区分场景偏色和分色。可手动取色，或改选不同场景。',
  weak:'分色较弱或受个别镜头影响较大。可增加不同场景。',
  parallel:'两端色相接近，难以与整体光色区分。',
  unstable:'换一组镜头后方向不稳定。'
}
const title=(s,n='')=>`<div class="reportTitle"><strong>${s}</strong><small>${n}</small></div>`
const hint=s=>`<p class="reportText">${s}</p>`
const stats=pairs=>`<div class="reportSummary">${pairs.map(([label,val])=>`<div><small>${label}</small><b>${val}</b></div>`).join('')}</div>`
const chart=(kind,big=false)=>`<canvas class="chart ${big?'big':''}" data-plot="${kind}"></canvas>`
function table(head,data){
  return `<table class="reportTable"><thead><tr>${head.map(n=>`<th>${n}</th>`).join('')}</tr></thead><tbody>${data.map(([ts,...d])=>`<tr ${ts==null?'':'data-time="'+ts+'"'}>${d.map(v=>`<td>${v}</td>`).join('')}</tr>`).join('')}</tbody></table>`
}
function palette(p,wide=false){
  const accent=p.filter(v=>v.area<.16).sort((a,b)=>Math.hypot(...b.lab.slice(1))-Math.hypot(...a.lab.slice(1)))[0]
  return `<div class="strip">${p.map(v=>`<button title="${hex(v.rgb)} · ${pct(v.area)}" data-copy="${hex(v.rgb)}" style="background:${color(v.rgb)};flex:${v.area}"></button>`).join('')}</div>`+
  p.map((v,i)=>`<button data-copy="${hex(v.rgb)}" title="复制色值" class="swatch"><i style="background:${color(v.rgb)}"></i>${hex(v.rgb)} <small>${!i?'主色':v===accent&&Math.hypot(...v.lab.slice(1))>.035?'强调候选':''}</small><span class="spring"></span>${wide?'L '+nfmt(v.lab[0])+'　C '+nfmt(Math.hypot(...v.lab.slice(1)),3)+'　':''}${pct(v.area)}</button>`).join('')
}
function tooltip(bin,fields){
  return fields.map(([k,v])=>k+' '+v).join('  ·  ')
}
export function drawCharts(s){
  const r=s.asset?.report
  if(!r)return
  const m=r.charts
  for(const node of $$('canvas[data-plot]')){
    const props=fitCanvas(node)
    if(!props)continue
    const [c,width,height]=props
    const kind=node.dataset.plot
    const x=35,y=12,w=width-48,h=height-35
    if(w<40)return
    c.font='10px Consolas';c.textAlign='right';c.textBaseline='middle'
    const label=(t,a,b)=>{c.fillStyle='#bcbcbc';c.fillText(t,a,b)}
    function grid(top,bottom,n=4,k=2){
      for(let i=0;i<=n;i++){
        const py=y+i*h/n
        c.fillStyle='#363636';c.fillRect(x,py,w,1)
        label(nfmt(top-(top-bottom)*i/n,k),x-5,py)
      }
    }
    const axis=(max=100)=>{
      for(let i=0;i<=4;i++)label(i*max/4+(max===100?'%':'°'),x+w*i/4+8,y+h+13)
    }
    const plot=(values,col,range,mid=y+h/2)=>{
      c.strokeStyle=col;c.lineWidth=1.5;c.beginPath()
      let last=false
      values.forEach((v,i)=>{
        if(v==null){last=false;return}
        const u=x+(i+.5)/values.length*w,t=mid-v/range*h/2
        if(last)c.lineTo(u,t);else c.moveTo(u,t)
        last=true
      });c.stroke()
    }
    let info=()=>null
    if(kind==='curves'){
      const max=Math.max(.04,Math.ceil(Math.max(...m.curve.flatMap(v=>[Math.abs(v[2]),Math.abs(v[3]),v[4]]))*20)/20)
      grid(max,-max);axis()
      const scale=Math.max(...m.curve.map(b=>b[0]))
      for(let i=0;i<64;i++){
        const n=m.curve[i][0]/scale
        c.fillStyle='#ffffff15';c.fillRect(x+i*w/64,y+h*(1-n),w/64,h*n)
      }
      for(const [j,q] of [[2,'#ef817d'],[3,'#e9c568'],[4,'#70b9fd']])plot(m.curve.map(b=>b[0]>0?b[j]:null),q,max)
      info=u=>{
        const j=Math.floor(u*64),b=m.curve[j]
        if(!b[0])return '此明度档无样本'
        return tooltip(j,[['L',nfmt(b[1],3)],['a',nfmt(b[2],3)],['b',nfmt(b[3],3)],['C',nfmt(b[4],3)],['色散',nfmt(b[5],3)],['占比',pct(b[0])]])
      }
    }
    if(kind==='hues'){
      const max=Math.max(.02,...m.hue.map(b=>b[0]))
      grid(max*100,0,4,1);axis(360)
      for(let i=0;i<72;i++){
        const z=m.hue[i][0]/max
        c.fillStyle='oklch(73% 0.14 '+(i*5+2.5)+')';c.fillRect(x+w*i/72,y+h*(1-z),Math.max(1,w/72-.6),z*h)
      }
      plot(m.hue.map(v=>v[0]?v[3]:null),'#ddd',.18,y+h)
      info=u=>{const j=Math.floor(u*72),v=m.hue[j];return tooltip(j,[['色相',j*5+'°–'+(j+1)*5+'°'],['占比',pct(v[0])],['明度',nfmt(v[1])],['彩度',nfmt(v[2],3)],['P90',nfmt(v[3],3)]])}
    }
    if(['joint','occur'].includes(kind)){
      const isJoint=kind==='joint'
      const n=isJoint?16:72
      const arr=isJoint?m.light_hue:m.occur
      const max=Math.max(1e-9,...arr)
      grid(isJoint?100:360,0,4,0);axis(360)
      for(let i=0;i<72;i++)for(let k=0;k<n;k++){
        const v=arr[i*n+k]
        if(!v)continue
        const a=Math.pow(v/max,.4)
        c.fillStyle=isJoint?`oklch(${24+a*60}% 0.13 ${i*5+2.5})`:`rgb(${Math.floor(36+190*a)} ${Math.floor(39+156*a)} ${Math.floor(46+55*a)})`
        c.fillRect(x+i*w/72,y+h-(k+1)*h/n,w/72+.6,h/n+.6)
      }
      info=(u,v)=>{const i=Math.floor(u*72),k=clamp(Math.floor((1-v)*n),0,n-1);return '色相 '+5*i+'° · '+(isJoint?'明度 '+pct(k/n):'色相 '+5*k+'°')+' · '+pct(arr[i*n+k],2)}
    }
    if(kind==='spatial'){
      c.textAlign='center'
      m.spatial.forEach(([l,a,b],i)=>{
        const x=width*(i%4)/4,y=height*Math.floor(i/4)/3
        c.fillStyle=`oklab(${l} ${a} ${b})`;c.fillRect(x,y,width/4-1,height/3-1)
        c.fillStyle=l<.65?'#eee':'#161616';c.fillText('L '+nfmt(l),x+width/8,y+height/6)
      })
    }
    node.onpointermove=e=>{
      const t=info(clamp((e.offsetX-x)/w,0,.99999),clamp((e.offsetY-y)/h,0,.99999))
      if(t)node.title=t
    }
  }
}
function evidence(r){
  const e=r.model, c=r.charts
  const found=new Map()
  for(const f of r.frames)if(!found.has(f.group))found.set(f.group,f)
  return title('色调参考',(e.reference_method?esc(e.reference_method)+' · ':'')+(e.reference?'可试用':'未启用'))+
    hint(e.reference?'按局部明暗变化与跨画面色调分布估计，保留部分现场色彩。':'取样区域过小，或支撑色调的信号很弱。')+
    stats([['暗部有效面积',pct(e.coverage[0],1)],['亮部有效面积',pct(e.coverage[1],1)]])+
    title('共同分色',e.grade?'可试用':'仅测量')+hint(reasons[e.reason])+
    stats([['有效时间组',e.usable+' / '+r.groups],['不同构图',e.distinct>=36?'≥36 组':e.distinct+' 组'],['同方向',e.folds?e.supports+' 组':'—'],['留出后稳定',e.folds?e.retained+' / '+e.folds:'—']])+
    (e.folds?title('分色测量',esc(e.method)+' · 测量值')+
      (e.grade&&e.corroboration[1]<.95?hint('亮度覆盖或独立纹理支持有限，已减弱高光调整。'):'')+
      (e.grade&&e.route==='highlights'?hint('亮部偏向稳定，暗部证据较弱。建议已降低强度，请用照片复核。'):'')+
      (e.grade&&e.route==='temporal'?hint('至少 18 组不同画面支持跨时段估计，建议已降低强度。'):'')+
      (e.grade&&e.shadow_trim>.01?hint('高光已能解释部分分色，减少了暗部的补色。'):'')+
      (e.grade&&e.uncertain_trim>.01?hint('高光随镜头变化较大，已减弱建议。'):'')+
      stats([['分色幅度',nfmt(e.split,4)],['当前阈值',nfmt(e.floor,4)]])+
      table(['响应','暗部','高光','夹角'],[[null,'灰阶位移',nfmt(e.low),nfmt(e.high),e.low&&e.high?nfmt(e.angle,0)+'°':'—']])+
      hint('分色和阈值按调色参数计算。逐组排除后高光强度的波动为 '+nfmt(e.light_spread,4)+'。灰阶位移使用 OKLab × 100。'):'')+
    title('画面测量',c.samples+' 帧')+stats([['明度中位数',nfmt(c.tonal_range[2],3)],['平均彩度',nfmt(c.chroma,3)],['低彩度面积',pct(c.neutral)],['近黑 / 近白',pct(c.near_black,0)+' / '+pct(c.near_white,0)]])+
    (e.folds?title('时间组','点击回看')+
    table(['起始时间','相对彩度','权重','同向'],e.evidence.map(v=>{const f=found.get(v.group);return [f.time,tc(f.time,r.source.fps),nfmt(v.tint,3),pct(v.weight,2),v.agrees?'是':'否']}))+
    hint('权重表示每组的有效观测占比。每次去掉一组，检查其余镜头的分色方向是否保持。'):'')+
    (r.warnings.length?hint(esc(r.warnings.join(' · '))):'')
}
export function toneName([l,a,b]){
  const h=(Math.round(Math.atan2(b,a)*180/Math.PI/30)+12)%12
  const tint=Math.hypot(a,b)<.010?'近中性':['红紫','红','橙','黄','黄绿','绿','青绿','青','蓝','蓝紫','紫','品红'][h]
  return (l<.38?'暗调':l>.63?'亮调':'中调')+' · '+tint
}
function toneCards(r){
  if(!r.tones?.length)return ''
  const cards=r.tones.map(({anchor,stops,reference,members,center},i)=>{
    const f=r.frames[anchor],idx=stops.indexOf(anchor)
    const action=reference?'用这组色调':'设为影调目标'
    const tips=reference?'取用本组色轮参考，保留当前照片影调和入出点':'分色信号不足。只选择这组画面的彩度和明暗跨度，保留当前色轮'
    return `<div class="toneCard" data-tone="${i}" data-stop="${idx}">
      <button data-action="toneAnchor" class="toneAnchor"><span class="thumb" style="background:${color(f.swatch)}" data-shot="${anchor}"><small>${tc(f.time,r.source.fps)}</small></span>
        <span class="row"><i style="background:${color(f.swatch)}"></i><strong>${toneName(center)}</strong><span class="spring"></span><small>${members.length} 帧</small></span></button>
      <div class="row toneTools"><button data-action="toneBack" title="上一处" ${stops.length===1?'disabled':''}>‹</button><span class="toneCount" title="在同类时间组中定位">${idx+1}/${stops.length}</span><button data-action="toneNext" title="下一处" ${stops.length===1?'disabled':''}>›</button>
      <button data-action="${reference?'useTone':'aimTone'}" class="toneUse" title="${tips}">${action}</button></div>
    </div>`
  }).join('')
  return `<div class="toneTitle">相似色调<span id="toneHelp"></span></div><div class="toneGrid">${cards}</div><div class="toneTitle">代表帧<span>按画面分布选取</span></div>`
}
export function reports(s){
  const r=s.asset?.report
  if(!r){
    const empty=`<div class="itemEmpty">选择时间范围后开始分析<button class="textButton" data-action="analyze">分析选区</button></div>`
    for(const id of ['largeReport','swatches','curveSmall','evidence','representatives'])$('#'+id).innerHTML=empty
    return
  }
  const c=r.charts,d=c.tonal_range
  $('#swatches').innerHTML=palette(c.palette)
  const legend=`<p class="reportText"><span style="color:#ef817d">a 红绿</span>　<span style="color:#e9c568">b 黄蓝</span>　<span style="color:#70b9fd">C 彩度</span>　灰柱为像素分布</p>`
  $('#curveSmall').innerHTML=chart('curves')+legend
  $('#evidence').innerHTML=evidence(r)
  $('#largeReport').innerHTML=title('影调结构',r.decoder+' · '+nfmt(r.elapsed,2)+' s · '+r.width+' × '+r.height+' · '+c.samples+' 帧')+
    stats([['明度 P05',nfmt(d[1],3)],['明度 P50',nfmt(d[2],3)],['明度 P95',nfmt(d[3],3)],['有效跨度',nfmt(d[3]-d[1],3)],['局部明暗差',nfmt(c.local,3)],['通道达边界',pct(c.channel_edge)]])+
    title('色板','点击复制 sRGB')+palette(c.palette,true)+
    title('明度与偏色','64 档 · OKLab')+chart('curves',true)+legend+
    title('色相与彩度','72 档 · 5°')+chart('hues')+hint('柱高为全部像素占比，灰线为各色相的彩度 P90，满高 0.36。彩度低于 0.015 的像素不分配色相。')+
    title('色相 × 明度','像素占比')+chart('joint',true)+
    title('色相共现','同帧占比')+chart('occur',true)+hint('每种颜色在同一帧中占比均达到 1% 时计入共现。悬停查看数值。')+
    title('空间分区','4 × 3')+chart('spatial')+hint('分区显示各自的平均 OKLab 颜色。汇总图按有效像素计，分色拟合按时间组校正权重。')
  $('#representatives').innerHTML=toneCards(r)+'<div class="repGrid">'+r.representative.map((j,i)=>{
    const f=r.frames[j]
    return `<div class="tile" data-time="${f.time}"><div class="thumb" style="background:${color(f.swatch)}" data-shot="${j}"><small>${tc(f.time,r.source.fps)}</small></div><div class="label"><span>${i?'差异帧 '+i:'代表帧'} · L ${nfmt(f.median)}</span></div></div>`
  }).join('')+'</div>'
  requestAnimationFrame(()=>drawCharts(s))
}
