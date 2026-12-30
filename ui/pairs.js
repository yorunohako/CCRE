import {$,nfmt,esc,tc,clamp,icon} from './icons.js'
export const purposes={similar_light:'近明度 · 比偏色',similar_chroma:'近彩度 · 比明暗',similar_palette:'近色谱 · 比构图',closest_histogram:'分布最接近',opposite:'分布差异最大'}
function endpoints(state,a,b){
  return [a,b].map(u=>({index:state.assets.indexOf(u.asset),time:u.time,lab:u.lab,chroma:u.chroma}))
}
export function normalize(items,assets){
  if(!Array.isArray(items))return []
  function side(v){
    const asset=assets[v?.index]
    if(!asset||!Number.isFinite(v.time)||v.time<0||v.time>asset.info.duration+.01||!Array.isArray(v.lab)||v.lab.length!==3||
       v.lab.some(x=>!Number.isFinite(x)||Math.abs(x)>1.001)||!Number.isFinite(v.chroma))return
    return {asset,time:v.time,lab:v.lab,chroma:v.chroma}
  }
  return items.slice(0,4200).flatMap(v=>{
    const left=side(v?.left),right=side(v?.right)
    if(!left||!right||!Object.hasOwn(purposes,v.kind)||!Number.isFinite(v.hist)||!Number.isFinite(v.layout))return []
    return [{left,right,kind:v.kind,hist:v.hist,layout:v.layout,metric:v.metric==='cube'?'cube':'proxy'}]
  })
}
export function serializePairs(s){
  return s.pairs.flatMap(({left,right,kind,hist,layout,metric})=>{
    const [a,b]=endpoints(s,left,right)
    return a.index<0||b.index<0?[]:[{left:a,right:b,kind,hist,layout,metric}]
  })
}
function subset(a){
  const r=a.report
  if(!r)return []
  const active=r.frames.map((f,i)=>({f,i})).filter(z=>z.f.p95-z.f.p05>.12)
  const n=Math.min(48,active.length)
  return Array.from({length:n},(_,index)=>{
    const {f,i}=active[Math.floor((index+.5)*active.length/n)]
    const v=r.observations[i].pattern
    const mean=v.reduce((x,y)=>x+y,0)/v.length
    const z=f.density.reduce((p,q)=>p+q,0)
    return {asset:a,time:f.time,lab:[f.median,f.a,f.b],chroma:f.chroma,h:f.density.map(t=>Math.sqrt(t/z)),grid:v.map(x=>x-mean),group:f.group}
  })
}
function scores(left,right){
  const l=Math.abs(left.lab[0]-right.lab[0]),c=Math.abs(left.chroma-right.chroma)
  const tint=Math.hypot(left.lab[1]-right.lab[1],left.lab[2]-right.lab[2])
  let hist=0,layout=0
  for(let i=0;i<left.h.length;i++)hist+=(left.h[i]-right.h[i])**2
  for(let i=0;i<left.grid.length;i++)layout+=(left.grid[i]-right.grid[i])**2
  hist=Math.sqrt(.5*hist);layout=Math.sqrt(layout/left.grid.length)
  return {hist,layout,values:[tint-4*l,l-9*c,layout-.85*hist,-hist,hist+.8*tint]}
}
export function buildPairs(s){
  const sets=s.assets.map(subset).filter(x=>x.length)
  if(sets.length>32)throw Error('单次对照最多 32 份分析，请分为多个项目')
  const result=[]
  for(let i=0;i<sets.length;i++)for(let j=i;j<sets.length;j++){
    const winners=[]
    for(const a of sets[i])for(const b of sets[j]){
      if(i===j&&a.group>=b.group)continue
      const {hist,layout,values}=scores(a,b)
      values.forEach((value,k)=>{
        if(!winners[k]||winners[k].value<value)winners[k]={left:a,right:b,value,hist,layout,kind:Object.keys(purposes)[k],metric:'proxy'}
      })
    }
    result.push(...winners)
  }
  return result.sort((a,b)=>Number(a.left.asset===a.right.asset)-Number(b.left.asset===b.right.asset))
}
function chip(z){
  const [l,a,b]=z.lab
  const t=z.asset.title+'　'+tc(z.time,z.asset.info.fps)
  return `<div class="pairName" title="${esc(t)}"><i style="background:oklab(${clamp(l,0,1)} ${a} ${b})"></i><span>${esc(z.asset.title)}</span><small>${tc(z.time,z.asset.info.fps)}</small></div>`
}
export function pairList(s,q){
  const root=$('#items'),scroll=root.scrollTop
  root.className='scroll list'
  const indexes=s.pairs.map((v,i)=>[v,i]).filter(([v])=>(!s.purpose||v.kind===s.purpose)&&
    (v.left.asset.title+' '+v.right.asset.title+' '+purposes[v.kind]).toLowerCase().includes(q))
  $('#binCount').textContent=indexes.length+' 组'
  $('#binTitle').textContent='镜头对照'
  root.innerHTML=`<div class="pairHead row"><select id="purpose" class="flat" aria-label="对照条件"><option value="">全部条件</option>${Object.entries(purposes).map(([k,v])=>`<option value="${k}" ${s.purpose===k?'selected':''}>${v}</option>`).join('')}</select><span class="spring"></span><button class="textButton" data-action="buildPairs" title="基于项目中已有分析计算">计算</button></div>`+
    (indexes.map(([v,i])=>{
      const a=v.left,b=v.right
      return `<article class="pair ${s.pairIndex===i?'selected':''}" data-pair="${i}" tabindex="0">
        <div class="row"><b>${esc(purposes[v.kind])}</b><span class="spring"></span><button class="icon" data-reverse="${i}" title="交换电影与固定帧">${icon('compare',14)}</button></div>
        ${chip(a)+chip(b)}<small>ΔL ${nfmt(Math.abs(a.lab[0]-b.lab[0]),3)}　ΔC ${nfmt(Math.abs(a.chroma-b.chroma),3)}　H ${nfmt(v.hist,2)}</small></article>`
    }).join('')||'<div class="itemEmpty">完成片段分析后，点击“计算”。<br>单片可比较不同时间组，多片可跨片比较。</div>')
  root.scrollTop=scroll
  $('#purpose').onchange=e=>{s.purpose=e.target.value;root.scrollTop=0;pairList(s,q)}
}
