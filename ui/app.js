import {Photo} from './photo.js'
import {shell} from './shell.js'
import {purposes,normalize,serializePairs,buildPairs,pairList} from './pairs.js'
import {$,$$,btn,clamp,color,drag,esc,hex,icon,nfmt,parseTime,pct,tc,nextFrame} from './icons.js'
import {Timeline,cutTimes} from './timeline.js'
import {Player,token,packet,ready,input,grade,tone,opacity,cancel} from './player.js'
import {wheelDraw} from './graphics.js'
import {targetOf} from './tone.js'
import {drawCharts,reports,reasons,toneName} from './charts.js'
const {invoke,Channel}=window.__TAURI__.core
const win=window.__TAURI__.window.getCurrentWindow()
const S={assets:[],asset:null,pairs:[],pairIndex:-1,purpose:'',pairSeq:0,tab:{source:'view',bin:'project',sequence:'timeline',inspector:'color'},
  tool:'select',loop:false,compare:false,speed:0,
  project:'未命名项目',dirty:false,pin:null,binView:'grid',selected:null,task:null,panel:'sequence',max:null,load:0}
const ROOT=document.documentElement
shell()
let messageTimer,boot,drawId
const setText=(sel,val)=>{const node=$(sel);if(node&&node.textContent!==val)node.textContent=val}
const active=(key,v)=>$$('[data-action="'+key+'"]').forEach(x=>x.classList.toggle('active',!!v))
const disable=(key,v)=>$$('[data-action="'+key+'"]').forEach(x=>x.disabled=!!v)
function status(msg){setText('#status',String(msg))}
function tell(msg,bad=false){
  status(msg)
  clearTimeout(messageTimer)
  const n=$('#notice')
  n.textContent=String(msg);n.className=bad?'on error':'on'
  messageTimer=setTimeout(()=>n.className='',bad?5100:2400)
}
function error(e){
  const msg=String(e?.message??e)
  if(msg==='已取消')return
  tell(msg,true)
}
window.addEventListener('unhandledrejection',e=>error(e.reason))
window.addEventListener('error',e=>error(e.message))
async function copy(v){
  try{await navigator.clipboard.writeText(v);tell('已复制 '+v)}
  catch{dialog('色值',`<input type="text" value="${esc(v)}" readonly>`,'完成')}
}
const fullArea=()=>({x:0,y:0,w:1,h:1})
const timeline=new Timeline(S,{
  go:(...args)=>player.seek(...args),pause:()=>player.pause(),choose:chooseClip,rename:renameClip,
  marker:addMarker,range:dragRange,fill:fillStrip
})
const player=new Player(S,{
  timeline,status,error,copy,bin:renderBin,shots:shotImages,changed:refresh,area:changeArea,focus,maximize,
  open:()=>action('import'),sourceRequired,stale,showFilm:()=>tab('source','view'),
  frameMoved:()=>{gradeHint();planText()}
})
const photo=player.photo=new Photo(S,player,{dialog,status,tell,error})
function heading(){
  const name=(S.project||'未命名项目')+(S.dirty?' *':'')
  setText('#projectTitle',name)
  if(S.lastTitle!==name){win.setTitle('CCRE  ·  '+name);S.lastTitle=name}
}
function dirty(){
  if(!S.dirty){S.dirty=true;heading()}
}
const compact=a=>({start:a.start,end:a.end,clips:a.clips,marks:a.marks,chosen:a.chosen,area:a.area,
  grade:a.grade,tone:a.tone,mix:a.mix,blend:a.blend,bypass:a.bypass,kind:a.kind,settings:a.settings})
// Tone indices belong to one analysis. Keep the selection in undo history, not the project file.
const editable=a=>({...compact(a),styleChoice:a.styleChoice??null})
const snapshot=a=>structuredClone(editable(a))
function commit(a,before){
  if(!a||a!==S.asset||!before)return
  if(JSON.stringify(before)===JSON.stringify(editable(a)))return
  a.past.push(before);if(a.past.length>60)a.past.shift()
  a.future.length=0;dirty()
  historyButtons()
}
function change(f){
  const a=S.asset;if(!a)return
  const before=snapshot(a)
  f(a);commit(a,before);refresh()
}
function undo(reverse){
  const a=S.asset;if(!a)return
  const stack=reverse?a.future:a.past
  if(!stack.length)return
  ;(reverse?a.past:a.future).push(snapshot(a))
  Object.assign(a,stack.pop());S.selected=null;dirty();refresh()
}
function historyButtons(){disable('undo',!S.asset?.past.length);disable('redo',!S.asset?.future.length)}
function focus(id){
  if(!id)return
  S.panel=id
  $$('.panel[data-panel]').forEach(p=>p.classList.toggle('active',p.id===id))
}
function maximize(id){
  $$('.panel.maximized').forEach(p=>p.classList.remove('maximized'))
  S.max=S.max===id?null:id
  if(S.max)$('#'+id).classList.add('maximized')
  focus(id);layout()
}
function layout(){
  cancelAnimationFrame(drawId)
  drawId=requestAnimationFrame(()=>{timeline.request();player.surface();player.scope();drawCharts(S)})
}
function tab(id,key){
  if(id==='source'){
    if(key==='ref'&&!S.pin)return
    if(key==='photo'||key==='ref'){player.pause();player.stopBuffer()}
    if(key==='scopes'){
      const v=S.tab.source
      $('#scopeInput').value=v==='photo'&&photo.image?'photo':v==='ref'&&S.pin?'ref':'source'
    }
    S.compare=key==='ref';active('compare',S.compare);active('photo',key==='photo')
    $('#srcView').hidden=!['view','ref','photo'].includes(key)
    if(S.tab.source!==key)player.fit()
  }
  focus(id);S.tab[id]=key
  $$('[data-tab^="'+id+':"]').forEach(n=>n.classList.toggle('active',n.dataset.tab===id+':'+key))
  for(const [k,node] of Object.entries(({source:{scopes:'scopePage',data:'metadata',report:'largeReport'},sequence:{timeline:'timeline',frames:'representatives'},inspector:{color:'colorPage',evidence:'evidence'}})[id]||{})){
    $('#'+node).hidden=k!==key
  }
  if(id==='bin'){S.selected=null;$('#filter').value='';renderBin();if(key==='project'&&!S.load)void binThumbs()}
  if(id==='sequence'&&key==='frames')fetchShots()
  if(id==='source'){
    syncToneCards(S.asset,!S.asset?.report||!!stale(S.asset))
    player.timeFields();player.paint();photo.request()
    if(key==='view'&&player.frame)player.prime()
  }
  layout()
}
function focusFold(id){
  tab('inspector','color')
  $('#'+id).classList.add('open')
  $('#'+id).scrollIntoView({block:'nearest'})
}
function sourceRequired(){
  if(!S.asset){tell('请先导入视频');return}
  focusFold('sourceFold')
  tell('需要确认输入色彩空间和信号范围')
}
function toggleFold(id){$('#'+id).classList.toggle('open');layout()}
function setTool(t){
  if(t==='crop'||t==='picker'&&!['view','ref','photo'].includes(S.tab.source))tab('source','view')
  S.tool=t
  active('crop',t==='crop');active('picker',t==='picker')
  $('#srcStage').classList.toggle('crop',t==='crop');$('#srcStage').classList.toggle('picker',t==='picker')
  status(({select:'选择 · 拖动播放头定位，Shift 拖动建立选区',crop:'在源监视器中拖出取样框，双击还原全画面',picker:'悬停读取源画面预览 RGB，单击复制色值'})[t])
}
function sanitizeLabel(v,defaultName){
  return typeof v==='string'&&v.trim()?v.trim().slice(0,100):defaultName
}
function recipeOf(entry){
  const p=entry?.grade
  if(!Array.isArray(p)||p.length!==4||!p.every((v,i)=>Number.isFinite(v)&&v>=0&&v<=(i%2?360:.08)))return null
  const mask=entry.bypass===undefined?[false,false]:entry.bypass
  if(!Array.isArray(mask)||mask.length!==2||mask.some(x=>typeof x!=='boolean'))return null
  const t=entry.tone===undefined?[0,0]:entry.tone
  if(!Array.isArray(t)||t.length!==2||t.some((v,i)=>!Number.isFinite(v)||Math.abs(v)>(i?.5:1)))return null
  const mix=entry.mix===undefined?100:entry.mix
  // Before native layer mixing, existing projects scaled control values.
  const blend=entry.blend===undefined?(mix<100?'amount':'opacity'):entry.blend
  if(!Number.isFinite(mix)||mix<0||mix>100||!['amount','opacity'].includes(blend)||blend==='opacity'&&!Number.isInteger(mix))return null
  return {grade:[...p],tone:[...t],mix,blend,bypass:[...mask]}
}
function hasRecipe(a){
  const p=grade(a)
  return p[0]+p[2]>0||tone(a).some(Boolean)
}
function updateClipRecipe(remove=false){
  const a=S.asset
  if(!a?.chosen.length){tell('请先选择一个或多个已保存的选段');return}
  if(!remove&&!hasRecipe(a)){tell('当前没有可保存的调色变化');return}
  const ids=new Set(a.chosen)
  const clips=a.clips.filter(c=>ids.has(c.id))
  change(()=>{
    for(const c of clips){
      if(remove)delete c.recipe
      else c.recipe=recipeOf(a)
    }
  })
  if(!remove&&S.tab.bin!=='clips')tab('bin','clips')
  tell(remove?'已移除选段配方 · 可撤销':'已存入 '+clips.length+' 个选段 · 点击缩略图的“配方”可调出配方')
}
function recallClipRecipe(id){
  const a=S.asset
  if(!a)return
  const clip=a.clips.find(c=>c.id===(id??a.chosen.at(-1)))
  const value=recipeOf(clip?.recipe)
  if(!value){tell('请指定一个存有配方的选段');return}
  photo.before=false
  change(v=>{Object.assign(v,value);v.kind='recipe'})
  tell('已调出“'+clip.title+'”的配方 · '+value.mix+'% · 保留当前画面')
}
function makeAsset(info,prior){
  const duration=info.duration
  const a={info,title:info.name,
    time:info.first,start:0,end:duration,view:[0,duration],outFrames:new Map(),
    clips:[],marks:[],chosen:[],thumb:null,strip:[],area:fullArea(),grade:[0,210,0,40],tone:[0,0],mix:100,blend:'opacity',bypass:[false,false],kind:'off',past:[],future:[],
    profile:info.profile,signal:info.range,gpu:true,report:null,reportKey:'',settings:{scope:'range',mode:duration>90?'survey':'dense',freq:'0.5',interval:60,bars:true,detail:false}}
  if(!prior)return a
  if(info.modified!==prior.modified||info.size!==prior.size)throw Error(info.name+' 与保存工程时不同，已跳过过期记录')
  const finite=v=>typeof v==='number'&&Number.isFinite(v)
  function validRange(z){return z&&finite(z.start)&&finite(z.end)&&z.start>=0&&z.end<=duration+.001&&z.end>z.start}
  if(!validRange(prior)||!prior.clips.every(validRange)||prior.marks.some(m=>!m||!finite(m.time)||m.time<0||m.time>duration))throw Error('工程中的时间范围无效')
  a.title=sanitizeLabel(prior.title,info.name)
  a.start=prior.start;a.end=prior.end
  a.time=finite(prior.time)?clamp(prior.time,0,duration):a.start
  a.clips=prior.clips.map((v,i)=>{
    const c={title:sanitizeLabel(v.title,'片段 '+(i+1)),id:token(),start:v.start,end:v.end,tint:i%5}
    if(v.recipe!=null){
      const value=recipeOf(v.recipe)
      if(!value)throw Error('选段“'+c.title+'”中的配方无效')
      c.recipe=value
    }
    return c
  })
  a.chosen=a.clips.filter((_,i)=>prior.selected?.includes(i)).map(z=>z.id)
  a.marks=prior.marks.map((v,i)=>({title:sanitizeLabel(v.title,'标记 '+(i+1)),id:token(),time:v.time}))
  if(['sdr','pq','hlg','601','pal'].includes(prior.profile)&&!info.dolby)a.profile=prior.profile
  if(['full','limited'].includes(prior.signal)&&info.profile!=='dv5')a.signal=prior.signal
  a.gpu=prior.gpu!==false
  const v=prior.area
  if(v&&[v.x,v.y,v.w,v.h].every(finite)&&v.x>=0&&v.y>=0&&v.w>=.05&&v.h>=.05&&v.w+v.x<=1.000001&&v.h+v.y<=1.000001)a.area={x:v.x,y:v.y,w:v.w,h:v.h}
  const saved=recipeOf(prior)
  if(!saved&&(prior.grade!==undefined||prior.bypass!==undefined||prior.tone!==undefined||prior.blend!==undefined||prior.mix!==undefined))throw Error('工程中的调色参数无效')
  if(saved){Object.assign(a,saved);a.kind=a.grade[0]+a.grade[2]||a.tone.some(Boolean)?'custom':'off'}
  const z=prior.settings
  if(z&&['range','full','clips','frame'].includes(z.scope)&&['dense','survey','sparse'].includes(z.mode)&&['0','0.125','0.25','0.5','1','2'].includes(z.freq)&&finite(z.interval)){
    a.settings={scope:z.scope==='clips'&&!a.chosen.length?'range':z.scope,mode:z.mode,freq:z.freq,interval:clamp(z.interval,1,86400),bars:!!z.bars,detail:!!z.detail}
  }
  return a
}
function serialize(){
  return {schema:'CCRE-project-1',title:S.project,active:S.assets.indexOf(S.asset),pairs:serializePairs(S),assets:S.assets.map(a=>({
    path:a.info.path,title:a.title,size:a.info.size,modified:a.info.modified,profile:a.profile,signal:a.signal,gpu:a.gpu,time:a.time,
    ...compact(a),selected:a.clips.map((c,i)=>a.chosen.includes(c.id)?i:-1).filter(v=>v>=0)
  }))}
}
function release(a){
  if(a.thumb)URL.revokeObjectURL(a.thumb)
  for(const v of a.strip){URL.revokeObjectURL(v.url);v.img.close()}
  invoke('release',{id:a.info.id}).catch(()=>{})
}
function clearAll(){
  stopAnalysis();player.reset();S.assets.forEach(release)
  S.assets=[];S.asset=null;S.pairs=[];S.pairIndex=-1;S.pairSeq=0;S.purpose='';S.pin?.img.close();S.pin=null;S.compare=false;S.dirty=false;S.selected=null;S.project='未命名项目'
  S.loop=false;tab('source','view')
  renderReports();refresh()
}
async function canLeave(){
  if(!S.dirty)return true
  const answer=await dialog('保存更改',`<p>是否保存“${esc(S.project)}”中的选段、标记和配方？</p>`,'保存工程','取消','不保存')
  if(answer==='alt')return true
  return answer?await save('ccre'):false
}
function libraryBusy(busy){
  S.load=busy
  $('#workspace').inert=busy
  if(busy)hideMenu()
}
async function openProject(path){
  if(S.load)return
  libraryBusy(true)
  try{
    const project=await invoke('open_project',{path})
    if(!await canLeave())return
    const opened=[],failed=[]
    player.pause()
    for(const data of project.assets){
      let info
      try{
        status('正在定位 '+data.path)
        info=await invoke('inspect',{path:data.path,seq:token()})
        opened.push({data,item:makeAsset(info,data)})
      }catch(e){if(info)await invoke('release',{id:info.id});failed.push(String(e))}
    }
    if(!opened.length&&project.assets.length)throw Error('工程中没有可用的素材 · '+failed[0])
    clearAll()
    S.assets=opened.map(v=>v.item)
    S.pairs=normalize(project.pairs,project.assets.map(v=>opened.find(z=>z.data===v)?.item))
    S.project=sanitizeLabel(project.title,path.split(/[\\/]/).at(-1).replace(/\.ccre$/i,''))
    S.dirty=failed.length>0
    if(S.pairs.length){tab('bin','pairs');await showPair(0)}
    else await activate(opened.find(v=>v.data===project.assets[project.active])?.item||S.assets[0]||null)
    if(!S.pairs.length)void binThumbs()
    heading()
    if(failed.length)await dialog('部分素材未载入',`<p>${failed.map(esc).join('<br>')}</p>`,'知道了')
  }finally{libraryBusy(false)}
}
async function importPaths(paths){
  if(!paths?.length||S.load)return
  if(paths.length===1&&/\.ccre$/i.test(paths[0]))return openProject(paths[0])
  if(S.task)stopAnalysis()
  libraryBusy(true)
  player.pause();player.stopThumb()
  let first=null,added=0
  const failed=[]
  try{
    for(const path of paths){
      const other=S.assets.find(x=>x.info.path.toLowerCase()===path.toLowerCase())
      if(other){first??=other;continue}
      if(S.assets.length>=256){failed.push('该项目已有 256 个素材');break}
      try{
        status('正在读取视频轨 · '+path.split(/[\\/]/).at(-1))
        const info=await invoke('inspect',{path,seq:token()})
        const a=makeAsset(info,null)
        S.assets.push(a);first??=a;added++
      }catch(e){failed.push(path.split(/[\\/]/).at(-1)+' · '+e)}
    }
    if(first){
      if(added)dirty()
      tab('bin','project')
      await activate(first)
      if(added)status('已导入 '+added+' 个素材 · I / O 设入出点，Ctrl+Enter 保存选段')
      void binThumbs()
    }
    if(failed.length)await dialog('未能导入部分素材',`<p>${failed.map(esc).join('<br>')}</p>`,'知道了')
  }finally{libraryBusy(false)}
}
let librarySeq=0
async function binThumbs(){
  const job=++librarySeq
  for(const a of S.assets){
    if(job!==librarySeq||S.tab.bin!=='project'||S.speed||S.task)return
    if(a===S.asset||a.thumb||!ready(a))continue
    try{
      const result=packet(await invoke('still',{input:input(a,true),time:Math.max(a.info.first,Math.min(a.time||a.info.duration*.14,a.info.duration-.05)),width:256,direction:0,lane:'library',seq:token()}))
      if(!a.thumb&&S.assets.includes(a)){a.thumb=URL.createObjectURL(result.blob);renderBin()}
    }catch(e){if(String(e)!=='已取消')status('部分素材缩略图未能读取')}
  }
}
async function activate(a,paired=false){
  if(!paired){S.pairIndex=-1;S.pairSeq=0}
  if(S.asset===a&&a&&!paired){tab('source','view');return}
  if(S.task)stopAnalysis()
  player.reset();S.asset=a;S.selected=null;S.compare=false
  tab('source','view');tab('sequence','timeline')
  renderReports();refresh()
  if(!a)return
  if(!ready(a)){sourceRequired();return}
  await player.seek(a.time)
  if(S.asset===a&&!a.strip.length&&!paired)fillStrip()
}
function fillStrip(){
  const a=S.asset;if(!a||S.speed)return
  const [l,r]=a.view
  const n=Math.max(4,Math.min(14,Math.ceil($('#trackWrap').clientWidth/145)))
  const targets=Array.from({length:n},(_,k)=>l+(r-l)*(k+.5)/n)
  const clips=a.clips.filter(c=>c.end>l&&c.start<r).slice(0,9)
  const required=clips.filter(c=>!a.strip.some(v=>v.time>=c.start&&v.time<c.end)).map(c=>c.start)
  player.thumbnails([...required,...targets])
}
function renderReports(){reports(S);shotImages()}
function fetchShots(){
  const a=S.asset
  if(!a?.report||S.speed)return
  const related=S.tab.sequence==='frames'?a.report.tones.map(g=>g.anchor):[]
  player.thumbnails([...new Set([...related,...a.report.representative])].map(i=>a.report.frames[i].time))
}
function shotImages(){
  const a=S.asset
  if(S.tab.bin==='clips'||S.tab.bin==='marks')renderBin()
  if(!a?.report)return
  for(const item of $$('[data-shot]')){
    const v=a.report.frames[Number(item.dataset.shot)]
    const img=v&&a.strip.find(z=>Math.abs(z.time-v.time)<.55/a.info.fps)
    if(img&&!item.querySelector('img'))item.insertAdjacentHTML('afterbegin',`<img alt="" src="${img.url}">`)
  }
}

function renderBin(){
  const a=S.asset,kind=S.tab.bin,q=$('#filter').value.trim().toLowerCase()
  $('#bin .foot').hidden=kind==='pairs'
  if(kind==='pairs'){pairList(S,q);return}
  const list=kind==='project'?S.assets:kind==='clips'?a?.clips||[]:a?.marks||[]
  const rows=list.filter(v=>v.title.toLowerCase().includes(q))
  setText('#binCount',rows.length+' 项')
  setText('#binTitle',kind==='project'?S.project:a?.title||'未选择素材')
  const root=$('#items'),mode=kind==='marks'?'list':S.binView
  active('binGrid',mode==='grid');active('binList',mode==='list')
  $('#tileSize').disabled=mode==='list'
  root.className='scroll '+mode
  root.innerHTML=rows.map((v,i)=>{
    const id=v.info?.id||v.id
    const sel=v===a||kind==='clips'&&a.chosen.includes(id)||kind==='marks'&&S.selected===id
    const near=kind==='project'?null:a.strip.filter(z=>kind!=='clips'||z.time>=v.start&&z.time<v.end).reduce((t,x)=>!t||Math.abs(x.time-(v.start??v.time))<Math.abs(t.time-(v.start??v.time))?x:t,null)
    const url=v.info?v.thumb:near?.url
    const duration=v.info?tc(v.info.duration,v.info.fps):kind==='marks'?tc(v.time,a.info.fps):tc(v.end-v.start,a.info.fps)
    return `<div class="tile ${sel?'selected':''}" data-item="${id}" title="${esc(v.title)}" tabindex="0">
      <div class="thumb">${url?`<img src="${url}" alt="">`:icon(kind==='marks'?'marker':'film',20)}<small>${duration}</small>${v.recipe?`<button class="recall" data-action="loadRecipe" data-clip="${id}" aria-label="调出${esc(v.title)}的配方" title="调出这份配方，保留当前画面 · ${v.recipe.mix}%">配方</button>`:''}</div>
      <div class="label">${icon(kind==='marks'?'marker':v.info?'video':'range',13)}<span>${esc(v.title)}</span><small class="meta">${duration}${v.info?'　'+v.info.width+'×'+v.info.height:''}</small></div>
    </div>`
  }).join('')||`<div class="itemEmpty">${q?'没有匹配项':kind==='project'?'双击此处导入素材':kind==='clips'?'I / O 设定范围，Ctrl+Enter 保存选段':'按 M 添加时间标记'}</div>`
}
async function showPair(i,reverse=false){
  const pair=S.pairs[i]
  if(!pair)return
  const left=reverse?pair.right:pair.left,right=reverse?pair.left:pair.right
  if(!ready(left.asset)||!ready(right.asset)){tell('请先确认两份素材的输入空间与信号范围');return}
  player.pause();player.cancelSeek();player.stopThumb();player.stopBuffer();librarySeq++
  const seq=S.pairSeq=token()
  S.pairIndex=i
  status('正在定位两个时间点…')
  const ref=packet(await invoke('still',{input:input(left.asset,true),time:left.time,width:1440,direction:0,lane:'compare',seq}))
  if(S.pairSeq!==seq)return
  const img=await createImageBitmap(ref.blob)
  if(S.pairSeq!==seq){img.close();return}
  S.pin?.img.close()
  S.pin={img,report:null,title:left.asset.title,time:ref.time,info:left.asset.info}
  const a=right.asset
  a.time=right.time
  const clip=a.clips.find(c=>Math.abs((c.start+c.end)/2-a.time)<.02)
  if(clip){a.start=clip.start;a.end=clip.end;a.chosen=[clip.id];a.settings.scope='range'}
  S.compare=false
  await activate(a,true)
  if(S.pairSeq!==seq)return
  const delta=Math.abs(left.lab[0]-right.lab[0])
  const cast=Math.hypot(left.lab[1]-right.lab[1],left.lab[2]-right.lab[2])
  const window=Math.min(36,a.info.duration)
  timeline.set(a.time-window*.5,a.time+window*.5)
  refresh()
  status(purposes[pair.kind]+'  ·  ΔL '+nfmt(delta,4)+'  ·  平均色度向量差 '+nfmt(cast,4)+'  ·  '+(pair.metric==='cube'?'三维色谱':'明度与色相')+' H 距离 '+nfmt(pair.hist,3)+'  ·  Q 切换 A / B')
}
function binItem(e){
  const node=e.target.closest('[data-item]')
  const a=S.asset,kind=S.tab.bin
  if(!node)return
  const id=Number(node.dataset.item)
  if(kind==='project')return activate(S.assets.find(x=>x.info.id===id))
  if(!a)return
  if(kind==='clips'){
    const v=a.clips.find(x=>x.id===id)
    if(v)chooseClip(v,e.ctrlKey||e.metaKey,e.shiftKey)
  }else{
    const m=a.marks.find(x=>x.id===id)
    if(m){S.selected=id;player.seek(m.time);renderBin()}
  }
}
function chooseClip(v,add=false,range=false){
  const a=S.asset;if(!a)return
  const anchor=a.chosen.includes(a.clipAnchor)?a.clipAnchor:a.chosen.at(-1)
  const ids=range?$$('#items [data-item]').map(el=>Number(el.dataset.item)):[]
  const left=ids.indexOf(anchor),right=ids.indexOf(v.id)
  if(range&&left>=0&&right>=0){
    const between=ids.slice(Math.min(left,right),Math.max(left,right)+1)
    a.chosen=[...new Set([...(add?a.chosen:[]),...between])].filter(x=>x!==v.id)
    a.chosen.push(v.id)
  }else{
    a.clipAnchor=v.id
    if(add)a.chosen=a.chosen.includes(v.id)?a.chosen.filter(x=>x!==v.id):[...a.chosen,v.id]
    else a.chosen=[v.id]
  }
  const selected=a.clips.find(c=>c.id===a.chosen.at(-1))
  a.settings.scope=a.chosen.length>1?'clips':'range'
  if(!selected){S.selected=null;refresh();return}
  a.start=selected.start;a.end=selected.end
  if(a.settings.scope==='range'&&a.end-a.start<=90)a.settings.mode='dense'
  S.selected=selected.id;S.tab.bin==='marks'&&tab('bin','clips')
  player.seek(selected.start);refresh()
}
function dragRange(l,r,end,init){
  const a=S.asset;if(!a)return
  if(!S.rangeBefore)S.rangeBefore=snapshot(a)
  a.start=l;a.end=r
  a.settings.scope='range';a.chosen=[]
  player.timeFields();planText()
  if(end){
    if(r-l<=90&&init[1]-init[0]>90)a.settings.mode='dense'
    commit(a,S.rangeBefore);S.rangeBefore=null;refresh()
  }
}
async function nearestFrame(a,time,direction){
  const cached=player.cached(time,direction)
  if(cached)return cached.time
  const v=packet(await invoke('still',{input:input(a,true),time,direction,width:160,lane:'compare',seq:token()}))
  return v.time
}
async function editRange(){
  const a=S.asset
  if(!ready(a)){sourceRequired();return}
  if($('#dialog').open)return
  if(S.task?.shot){tell('请等待镜头定位完成或按 Esc 取消');return}
  player.pause()
  const current=a.chosen.length===1&&a.clips.find(c=>c.id===a.chosen[0])
  const end=a.info.duration,fps=a.info.fps
  const ok=dialog('精确选段',`<p class="cutText">${esc(a.title)}　·　${end.toFixed(6)} 秒</p>
    <div class="rangeInputs">
      <label>起点（包含）<input type="text" id="rangeStart" autocomplete="off" maxlength="28" value="${a.start.toFixed(6)}"></label>
      <label>结束边界（不含）<input type="text" id="rangeEnd" autocomplete="off" maxlength="28" value="${a.end.toFixed(6)}"></label>
    </div>
    <p id="rangeStatus" role="status"></p>
    ${current?`<p><label><input type="checkbox" id="updateClip"> 同时更新已保存的“${esc(current.title)}”</label></p>`:''}
    <p class="hint">可输入秒数或 HH:MM:SS:FF。时间码按标称帧率换算，变帧率素材建议输入秒数。选取时间戳落在区间内的帧。</p>`,'设置选区','取消')
  const form=$('#dialog'),from=$('#rangeStart'),to=$('#rangeEnd')
  if(!from||!to)return
  const values=()=>{
    const l=parseTime(from.value.trim(),fps),v=parseTime(to.value.trim(),fps)
    const r=Math.abs(v-end)<.000001?end:v
    const err=!Number.isFinite(l)||!Number.isFinite(r)?'请填写两个有效时间':l<0||r>end?'选区超出素材时长':r-l<.000002?'结束边界必须晚于起点':''
    const output=$('#rangeStatus')
    output.textContent=err||'时长　'+(r-l).toFixed(6)+' 秒'
    output.classList.toggle('invalid',!!err)
    form.querySelector('[data-dialog=ok]').disabled=!!err
    return err?null:[l,r]
  }
  from.oninput=to.oninput=values;values()
  if(!await ok||S.asset!==a)return
  const range=values();if(!range)return
  const [l,r]=range,revise=current&&$('#updateClip').checked
  const before=JSON.stringify([a.start,a.end,a.chosen,a.profile,a.signal])
  const last=await nearestFrame(a,r,-1)
  if(S.asset!==a||before!==JSON.stringify([a.start,a.end,a.chosen,a.profile,a.signal])||revise&&!a.clips.includes(current))return
  if(last<l-.000001||last>=r){tell('选区内没有视频帧，请扩大范围');return}
  player.rememberOut(a,r,last)
  change(v=>{
    if(revise){current.start=l;current.end=r}
    else v.chosen=[]
    v.start=l;v.end=r;v.settings.scope='range'
    if(r-l<=90)v.settings.mode='dense'
  })
  timeline.set(l-(r-l)*.15,r+(r-l)*.15)
  await player.seek(l)
  if(S.asset===a&&a.start===l&&a.end===r&&a.time>=l-.000001&&a.time<r){
    status((revise?'选段已更新':'已设置选区')+' · 首帧 '+a.time.toFixed(6)+' 秒 · 末帧 '+last.toFixed(6)+' 秒')
  }
}
async function mark(inPoint){
  const a=S.asset;if(!ready(a))return
  player.pause()
  if(S.tab.source!=='view'){tab('source','view');tell('已回到电影，请确认画面后设定边界');return}
  if(player.seekId||!player.frame||Math.abs(a.time-player.frame.time)>.000002){tell('请等当前帧定位完成');return}
  const time=player.frame.time
  let next=a.info.duration
  if(!inPoint){
    const result=await nearestFrame(a,time,1)
    if(a!==S.asset||player.frame?.time!==time)return
    if(result>time+.000001){
      next=result
      a.variableRate||=Math.abs((result-time)*a.info.fps-1)>.12
    }
  }
  change(v=>{
    if(inPoint){
      v.start=time
      if(v.start>=v.end-1e-6)v.end=v.info.duration
    }else{
      v.end=Math.min(v.info.duration,next)
      player.rememberOut(v,v.end,time)
      if(v.end<=v.start+1e-6)v.start=0
    }
    v.chosen=[];v.settings.scope='range'
    if(v.end-v.start<=90)v.settings.mode='dense'
  })
  status((inPoint?'入点  ':'出点  ')+tc(time,a.info.fps)+' · 已包含当前帧')
}
function createClip(a,l,r){
  const clip={id:token(),start:l,end:r,title:'选段 '+String(a.clips.length+1).padStart(2,'0'),tint:(a.clips.length+1)%5}
  a.clips.push(clip)
  return clip
}
function addClip(){
  const a=S.asset;if(!a)return
  const exists=a.clips.find(z=>Math.abs(z.start-a.start)<1e-6&&Math.abs(z.end-a.end)<1e-6)
  if(exists){tab('bin','clips');chooseClip(exists);tell('相同范围的选段已存在');return}
  change(v=>{
    if(a.clips.length>=4096)throw Error('这个素材中的选段已达上限')
    v.chosen=[createClip(v,v.start,v.end).id]
  })
  tab('bin','clips');$('#items').scrollTop=$('#items').scrollHeight
  status('已保存 · 双击重命名，Ctrl 多选，Shift 连选')
  if(!S.speed)player.thumbnails([a.start])
}
function addMarker(){
  const a=S.asset;if(!a)return
  const existing=a.marks.find(v=>Math.abs(v.time-a.time)<.000002)
  if(existing){renameClip(existing);return}
  if(a.marks.length>=4096){tell('这个素材中的标记已达 4096 个');return}
  const m={time:a.time,id:token(),title:'标记 '+String(a.marks.length+1).padStart(2,'0')}
  change(v=>{v.marks.push(m);v.marks.sort((x,y)=>x.time-y.time)})
  if(S.tab.bin==='marks'){S.selected=m.id;renderBin()}
  status('已添加标记 · '+tc(a.time,a.info.fps))
}
async function renameClip(v){
  if(!v)return
  const value=await promptText('重命名',v.title)
  if(value)change(()=>v.title=value)
}
async function remove(){
  const a=S.asset;if(!a||S.tab.bin==='pairs'&&S.panel==='bin')return
  if(S.tab.bin==='project'&&S.panel!=='sequence'){
    const ok=await dialog('移除素材',`<p>从项目中移除“${esc(a.title)}”和它的选段记录？原文件保留。</p>`,'移除','取消')
    if(!ok)return
    S.assets=S.assets.filter(v=>v!==a);S.pairs=S.pairs.filter(v=>v.left.asset!==a&&v.right.asset!==a)
    if(S.pin?.info.id===a.info.id){S.pin.img.close();S.pin=null;S.compare=false}
    release(a)
    await activate(S.assets[0]||null);dirty()
  }else if(S.tab.bin==='marks'&&S.panel!=='sequence'){
    change(v=>v.marks=v.marks.filter(m=>m.id!==S.selected));S.selected=null
  }else if(a.chosen.length){
    change(v=>{v.clips=v.clips.filter(c=>!v.chosen.includes(c.id));v.chosen=[];v.settings.scope='range'})
  }
}
function snapCut(direction){
  const a=S.asset;if(!a)return
  const list=[0,a.info.duration,...a.marks.map(m=>m.time),...a.clips.flatMap(c=>[c.start,c.end]),...cutTimes(a)]
  const next=list.filter(t=>(t-a.time)*direction>.000002).sort((x,y)=>(x-y)*direction)[0]
  if(next!==undefined)player.seek(next)
}
function shotAt(a,time){
  const r=a.report, q=r?.request
  // Reuse only a full-frame, native-cadence result. An arbitrary range edge
  // and the next sparse thumbnail do not identify a cut.
  if(q?.mode==='dense'&&!q.interval&&q.bars===a.settings.bars&&sameArea(q.area,fullArea())){
    const j=r.frames.findIndex(f=>Math.abs(f.time-time)<.000002)
    if(j>=0){
      const idx=r.frames[j].range
      const range=q.spans[idx],cuts=r.cuts.filter(i=>r.frames[i].range===idx)
      const i=cuts.findLast(i=>i<=j),k=cuts.find(i=>i>j)
      const start=i!=null?r.frames[i].time:range.start===0?0:null
      const end=k!=null?r.frames[k].time:range.end===a.info.duration?range.end:null
      if(start!=null&&end!=null){
        const last=k!=null?r.frames[k-1]:r.frames.findLast(f=>f.range===idx)
        return {start,end,last:last.time}
      }
    }
  }
  if(a.nearby?.bars===a.settings.bars)return a.nearby.shots.find(s=>time>=s.start&&time<s.end)
}
function useShot(a,shot,message){
  const {start,end,last}=shot
  player.rememberOut(a,end,last)
  change(v=>{
    v.start=start;v.end=end;v.chosen=[];v.settings.scope='range'
    if(end-start<=90)v.settings.mode='dense'
  })
  tab('source','view')
  if(S.tab.sequence!=='timeline')tab('sequence','timeline')
  const span=end-start,[left,right]=a.view
  if(span<(right-left)*.15||start<left||end>right)timeline.set(start-span*.48,end+span*.48)
  status(message+' · '+tc(start,a.info.fps)+' – '+tc(last,a.info.fps)+' · Ctrl+Enter 保存选段')
}
async function selectShot(){
  const a=S.asset
  if(!ready(a)){sourceRequired();return}
  if(S.task){if(S.task.shot)stopAnalysis();else tell('请先等待分析完成，或按 Esc 取消');return}
  if(S.tab.source!=='view'){tab('source','view');tell('已回到电影，请确认画面后按 X');return}
  player.pause()
  const time=player.frame?.time
  if(player.seekId||time==null||a.time!==time){tell('请等播放头定位到当前帧');return}
  const known=shotAt(a,time)
  if(known){useShot(a,known,'按逐帧切点选取镜头候选');return}
  const bars=a.settings.bars
  const initial=JSON.stringify([a.start,a.end,a.chosen,a.settings])
  const {seq,progress}=startScan(a,'shot')
  active('shot',true)
  try{
    const extended=!!(a.nearby?.extendable&&a.nearby.bars===bars&&a.nearby.time===time)
    const r=await invoke('locate_shot',{input:input(a),time,bars,extended,seq,progress})
    if(S.task?.seq!==seq||a!==S.asset)return
    S.task=null
    if(a.time!==time||player.seekId||S.speed||S.tab.source!=='view'||initial!==JSON.stringify([a.start,a.end,a.chosen,a.settings])){
      status('播放头或选区已变化，未覆盖当前操作');return
    }
    a.nearby={...r,bars,time}
    timeline.request()
    const shot=shotAt(a,time)
    if(!shot){
      const edge=r.cuts.some(t=>t<=time)?'只找到前一处切点，按 ↑ 回看。':r.cuts.some(t=>t>time)?'只找到后一处切点，按 ↓ 回看。':'未找到切点。'
      tell(edge+(r.extendable?'原选区已保留。原位再按 X 继续找，最远 2 分钟。':'已保留原选区，可按 I / O 标记。'));return
    }
    useShot(a,shot,'镜头候选 · '+r.decoder+' · '+r.frames+' 帧'+(r.reused?'，复用 '+r.reused+' 帧':'')+' · '+nfmt(r.elapsed,2)+' 秒')
  }catch(e){if(S.task?.seq===seq)error(e)}
  finally{if(S.task?.seq===seq)S.task=null;if(!S.task?.shot)active('shot',false);planText();player.prime()}
}
function shotMarks(){
  const a=S.asset,r=a?.report
  if(!r?.cuts.length){tell('当前结果没有切点候选。可切换连续逐帧扫描。');return}
  const marks=[...a.marks]
  const existing=a.marks.map(v=>v.time).sort((a,b)=>a-b)
  let cursor=0
  for(const [j,i] of r.cuts.entries()){
    const time=r.frames[i].time
    while(cursor<existing.length&&existing[cursor]<time-.000002)cursor++
    if(cursor<existing.length&&Math.abs(existing[cursor]-time)<.000002)continue
    if(marks.length>=4096){tell('合计超过 4096 个标记，请缩短分析范围或先移除部分标记');return}
    marks.push({id:token(),time,title:'切点候选 '+String(j+1).padStart(2,'0')})
  }
  if(marks.length!==a.marks.length)change(v=>v.marks=marks.sort((x,y)=>x.time-y.time))
  tab('bin','marks')
}
function changeArea(v){
  change(a=>a.area=v);setTool('select')
}
function requested(a){
  const z=a.settings
  let spans=z.scope==='full'?[{start:0,end:a.info.duration}]:z.scope==='frame'?[{start:a.time,end:Math.min(a.info.duration+.01,a.time+2/a.info.fps)}]:z.scope==='clips'?a.clips.filter(v=>a.chosen.includes(v.id)).map(({start,end})=>({start,end})):[{start:a.start,end:a.end}]
  spans=spans.sort((x,y)=>x.start-y.start).reduce((out,v)=>{
    const last=out.at(-1)
    if(last&&v.start<=last.end+.000001)last.end=Math.max(v.end,last.end)
    else out.push(v)
    return out
  },[])
  const mode=z.scope==='frame'?'frame':z.mode
  return {input:input(a),spans,mode,interval:mode==='dense'?Number(z.freq):Number(z.interval),bars:z.bars,area:{...a.area},detail:z.detail}
}
function workload(r,a){
  let frames=0,seconds=0
  for(const z of r.spans){
    const len=z.end-z.start
    seconds+=len
    frames+=r.mode==='frame'?1:r.mode==='dense'?Math.ceil(len/Math.max(1/a.info.fps,r.interval)):Math.ceil(len/r.interval)*(r.mode==='survey'?4:1)
  }
  const limit=r.mode==='dense'?12000:r.mode==='survey'?2880:720
  return {frames,seconds,tooMany:frames>limit}
}
function planText(){
  if(S.task)return
  const a=S.asset,run=$('#run')
  run.textContent='分析选区';run.disabled=!ready(a)
  $('.progress').hidden=true
  if(!a){setText('#planText','导入视频后标记范围');return}
  if(!ready(a)){setText('#planText','请先确认输入色彩');return}
  const r=requested(a),w=workload(r,a)
  run.textContent=({frame:'分析当前帧',clips:'分析所选片段',range:'分析选区',full:'分析全片'})[a.settings.scope]
  run.disabled=!w.frames||w.tooMany
  setText('#planText',w.tooMany?'取样过密，请改用等时分组或缩短选区':!w.frames?'先在选段面板选中需要的片段':`${r.spans.length} 段 · ${nfmt(w.seconds,2)} 秒 · 约 ${w.frames} 帧 · 16 位`)
}
function stopAnalysis(){
  if(!S.task)return
  const {seq,shot}=S.task
  cancel('analysis',seq);S.task=null
  if(shot)active('shot',false)
  status(shot?'已取消镜头定位，原选区不变':'分析已取消');planText()
}
function startScan(a,job){
  player.pause();player.stopThumb();player.stopBuffer()
  const seq=token(),progress=new Channel(),shot=job==='shot'
  S.task={seq,shot}
  $('#run').textContent=shot?'取消定位':'取消分析';$('#run').disabled=false
  $('.progress').hidden=false;$('.progress i').style.width='0%'
  const label=shot?'正在逐帧定位镜头 · Esc 取消':'正在分析 · 可继续浏览时间轴'
  setText('#planText',shot?'正在检查播放头两侧…':'正在读取选区…');status(label)
  progress.onmessage=p=>{
    if(seq!==S.task?.seq)return
    $('.progress i').style.width=p.fraction*100+'%'
    setText('#planText',tc(p.time,a.info.fps)+'  ·  '+p.frames+' / 约 '+p.planned+' 帧')
    if(shot)status('正在定位镜头 · 搜索范围至 '+[4,12,30,60,120][p.range]+' 秒 · 已扫描 '+p.frames+' 帧 · Esc 取消')
  }
  return {seq,progress}
}
async function analyze(){
  if(S.task){stopAnalysis();return}
  const a=S.asset
  if(!ready(a)){sourceRequired();return}
  const request=requested(a), budget=workload(request,a)
  if(!budget.frames||budget.tooMany){tell($('#planText').textContent);return}
  const key=JSON.stringify(request)
  const {seq,progress}=startScan(a,'analysis')
  try{
    const r=await invoke('analyze',{request,seq,progress})
    if(S.task?.seq!==seq||S.asset!==a)return
    if(a.report&&['reference','shared','direct','delta','tone','filmStyle','adapted'].includes(a.kind)&&a.reportKey!==key){
      a.kind='custom'
    }
    a.report=r;a.reportKey=key;a.reportSeq=seq;a.styleChoice=null;S.task=null
    if(r.request.mode==='dense'&&!r.request.interval){
      for(const [i,range] of r.request.spans.entries()){
        const last=r.frames.findLast(f=>f.range===i)
        if(last)player.rememberOut(a,range.end,last.time)
      }
      a.variableRate||=r.frames.some((f,i)=>i&&f.range===r.frames[i-1].range&&Math.abs((f.time-r.frames[i-1].time)*a.info.fps-1)>.12)
    }
    renderReports();refresh()
    $('#paletteFold').classList.add('open')
    $('#styleFold').classList.add('open')
    fetchShots()
    status(`分析完成 · ${r.frames.length} 帧 · ${r.groups} 个时间组 · ${r.cuts.length} 个切点候选 · ${nfmt(r.elapsed)} 秒 · ${r.decoder} 解码 · ${r.model.grade?'可试用共同分色':r.model.reference?'可试用色调参考 · '+reasons[r.model.reason]:reasons[r.model.reason]}`)
  }catch(e){if(S.task?.seq===seq)error(e)}
  finally{if(S.task?.seq===seq)S.task=null;planText();player.prime()}
}

const sameArea=(a,b)=>['x','y','w','h'].every(k=>Math.abs(a[k]-b[k])<1e-6)
function stale(a){return a?.report&&a.reportKey!==JSON.stringify(requested(a))}
let sourceReport
const strengthNames=['低','中','高']
const styleChoice=a=>a?.report&&a.styleChoice?.seq===a.reportSeq?a.styleChoice:null
const styleOf=(report,source)=>source===-1?report.style:report.tones[source]?.style
function syncToneCards(a,blocked){
  const help=$('#toneHelp')
  if(!help)return
  const source=styleChoice(a)?.source??-1
  const mode=photo.on?(blocked?'stale':String(source)):'film'
  if(help.dataset.mode===mode)return
  help.dataset.mode=mode
  const grid=$('.toneGrid')
  grid.classList.toggle('photoStyles',photo.on)
  help.textContent=!photo.on?'按明暗与颜色分组　·　点击原画定位，按 X 找镜头':
    blocked?'选区或取样设置已变化，请重新分析':'点缩略图切换电影风格　·　沿用当前档位和混合比例'
  for(const card of grid.querySelectorAll('.toneCard')){
    const i=Number(card.dataset.tone),button=card.querySelector('.toneAnchor')
    const picked=photo.on&&i===source
    card.classList.toggle('picked',picked)
    if(photo.on){
      const unavailable=blocked||!a.report.tones[i].style
      button.setAttribute('aria-pressed',String(picked))
      button.setAttribute('aria-disabled',String(unavailable))
      button.title=blocked?'请重新分析后再切换':unavailable?'本组明暗变化不足，无法生成电影风格':'在当前照片上使用'+toneName(a.report.tones[i].center)
    }else{
      button.removeAttribute('aria-pressed')
      button.removeAttribute('aria-disabled')
      button.title='定位到本组代表帧'
    }
  }
}
function updateStyle(a,blocked){
  const select=$('#styleSource'),choice=styleChoice(a),source=choice?.source??-1
  select.disabled=blocked
  if(select.value!==String(source))select.value=String(source)
  syncToneCards(a,blocked)
  const report=a?.report
  const style=blocked?null:styleOf(report,source)
  let level=-1
  if(style&&!a.bypass.some(Boolean)){
    const matches=look=>look.grade.every((x,i)=>x===a.grade[i])&&look.tone.every((x,i)=>x===a.tone[i])
    level=choice?.level!=null&&matches(style.levels[choice.level])?choice.level:style.levels.findIndex(matches)
  }
  photo.styleLevel=level
  for(const [i,button] of $$('.styleLevels button').entries()){
    button.disabled=!style
    button.setAttribute('aria-pressed',String(i===level))
  }
  const bands=$('#styleBands')
  bands.hidden=level<0
  if(level<0)bands.look=null
  else if(bands.look!==style.levels[level]){
    bands.look=style.levels[level]
    bands.replaceChildren(...bands.look.bands.map(([x,y],i)=>{
      const chip=document.createElement('i')
      chip.style.background='oklab('+(25+10*i)+'% '+x+' '+y+')'
      return chip
    }))
  }
  setText('#styleFold small',style?style.groups+' 组 · '+style.frames+' 帧':'')
  const hint=!report?'先分析整部影片或选区，再选择风格强度。':blocked?'选区已变化，请重新分析。':
    !style?'明暗变化不足，试试其他镜头。':level<0&&a.kind==='adapted'?'已按照片调整。可重新选档比较。':
    level<0?'选一档生成色轮、彩度和对比度。':
    !a.mix?'当前配方比例为 0%，请调高后查看。':
    ['低 · 侧重稳定偏色','中 · 兼顾光色与场景','高 · 强调场景配色'][level]+'　'+
    (style.groups===1?'单组取样':('彩度 '+nfmt(style.chroma,3)+' · 跨度 '+nfmt(style.span,2)))
  setText('#styleHint',hint)
  photo.fitStatus()
  return style
}
function selectStyle(source,level){
  const a=S.asset,blocked=!a?.report||!!stale(a)
  if(blocked){updateStyle(a,true);tell('选区或设置已变化，请重新分析');return}
  if(photo.fitting?.style)photo.fitting.cancel=true
  const last=photo.styleLevel>=0?photo.styleLevel:styleChoice(a)?.level
  if(level==null&&!photo.on){
    // In the film monitor the dropdown only prepares a source for the next level button.
    a.styleChoice={seq:a.reportSeq,source,level:last}
    updateStyle(a,false)
    return
  }
  const style=styleOf(a.report,source)
  if(!style){
    updateStyle(a,false)
    tell('本组明暗变化不足，已保留当前配方。请试试其他色调。')
    return
  }
  level??=last??1
  setStyle(style.levels[level],false,{seq:a.reportSeq,source,level})
  status('电影风格化 · '+strengthNames[level]+' · '+$('#styleSource').selectedOptions[0].text+
    ' · '+style.groups+' 组有效取样'+(photo.live?'':' · 按 F 联动暗房查看照片'))
}
function setStyle(look,adapted=false,choice=null){
  photo.before=false
  change(a=>{
    if(choice)a.styleChoice=choice
    a.grade=[...look.grade];a.tone=[...look.tone]
    a.bypass=[false,false];a.kind=adapted?'adapted':'filmStyle'
  })
  if(photo.live&&!photo.on)tab('source','photo')
}
function chosenTarget(a){
  if(!a?.report||$('#balanceSource').disabled)return null
  const idx=Number($('#balanceSource').value)
  return targetOf(a.report,a.report.tones[idx])
}
function updateTarget(a,old){
  const box=$('#balanceSource')
  if(sourceReport!==a?.report){
    sourceReport=a?.report
    box.replaceChildren(new Option('整个选区','-1'))
    for(const [i,t]of (sourceReport?.tones||[]).entries()){
      box.add(new Option((i+1)+' · '+toneName(t.center),String(i)))
    }
    box.value='-1'
    const select=$('#styleSource')
    select.replaceChildren(...Array.from(box.options,o=>new Option(o.text,o.value)))
    select.value='-1'
  }
  const blocked=!a?.report||!!old
  if(!blocked){
    const label=({full:'整部影片',range:'整个选区',frame:'当前帧',clips:'所选片段'})[a.settings.scope]
    const option=$('#styleSource').options[0]
    if(option.text!==label)option.text=label
  }
  if(box.disabled!==blocked){
    box.disabled=blocked
    photo.fitStatus()
  }
  let hint=''
  if(!blocked){
    const t=chosenTarget(a)
    if(t)hint='目标彩度 '+nfmt(t.chroma,3)+'　明暗跨度 '+nfmt(t.span,3)
  }
  setText('#goalRead',hint)
  updateStyle(a,blocked)
}
function installTone(){
  $('#styleSource').onchange=e=>selectStyle(Number(e.target.value))
  const choice=$('#balanceSource')
  choice.onchange=()=>{updateTarget(S.asset,stale(S.asset));photo.fitStatus()}
  for(const j of [0,1]){
    let prev,asset
    const bar=$('#toneBar'+j),number=$('#toneValue'+j)
    bar.oninput=()=>{
      if(!S.asset)return
      if(!prev||asset!==S.asset){asset=S.asset;prev=snapshot(asset)}
      photo.dragging=true
      asset.tone[j]=Number(bar.value)/100
      manual(asset);swatchUpdate()
    }
    bar.onchange=()=>{
      commit(asset,prev);prev=asset=null;photo.dragging=false
      photo.request()
    }
    bar.ondblclick=()=>change(a=>{a.tone[j]=0;manual(a)})
    number.onchange=()=>{
      if(!S.asset)return
      const v=number.valueAsNumber
      if(!Number.isFinite(v)||v<Number(number.min)||v>Number(number.max)){
        number.value=(S.asset.tone[j]*100).toFixed(1)
        error('输入值超出有效范围');return
      }
      change(a=>{a.tone[j]=v/100;manual(a)})
    }
    number.onblur=()=>requestAnimationFrame(swatchUpdate)
  }
}
function gradeHint(){
  const a=S.asset,m=a?.report?.model,old=stale(a)
  updateTarget(a,old)
  disable('reference',!m?.reference||old);disable('shared',!m?.grade||old);disable('direct',!m?.direct||old)
  disable('delta',!m||!S.pin?.report||old)
  for(const v of ['reference','shared','direct','delta'])active(v,a?.kind===v)
  let advice='分析选区后可提取分色，也可以手动调整。'
  if(old)advice='选区或设置已变化，图表保留上次结果。请重新分析。'
  else if(m){
    if(a.kind==='filmStyle')advice='已同时设置色轮和照片影调。混合比例可以独立调整。'
    else if(a.kind==='adapted')advice='已按原编辑调整。可撤销或重选原档比较。'
    else if(a.kind==='tone')advice='已取用一组相似画面的色调参考。其他测量仍对应整个选区。'
    else if(a.kind==='reference')advice='按纹理和明暗提取的试色配方。可调低比例，保留原有光色。'
    else if(a.kind==='direct')advice='取自成片颜色，包含原有光照与物体颜色。'
    else if(a.kind==='delta')advice='按参考版本到当前版本拟合。两版需为同一画面。'
    else if(!m.grade&&m.reference)advice='可试用色调参考。'+reasons[m.reason]
    else if(!m.grade&&!m.reference&&a.report.tones?.length){
      const n=a.report.tones.filter(t=>t.reference).length
      advice=n?'整段分色依据不足。“色调与代表帧”中有 '+n+' 组可单独试色。':'分色依据不足。可在“照片影调”匹配彩度和明暗跨度。'
    }
    else advice=reasons[m.reason]
  }
  setText('#gradeHint',advice)
  for(const el of $$('.toneUse'))el.disabled=!!old
  setText('[data-tab="source:report"]','色彩分析'+(old?' *':''))
  setText('[data-tab="inspector:evidence"]','测量依据'+(old?' *':''))
}
function swatchUpdate(){
  const a=S.asset
  const p=a?.grade||[0,210,0,40]
  for(let j=0;j<2;j++){
    const h=p[j*2+1]*Math.PI/180,r=p[j*2]/.08*47
    const wheel=$('[data-wheel="'+j+'"]')
    const on=!a?.bypass[j],toggle=$('#enable'+j)
    toggle.disabled=!a
    const label=j?'高光':'阴影'
    toggle.title=on?'暂时关闭'+label+' · 保留数值':'重新启用'+label
    if(toggle.getAttribute('aria-pressed')!==String(on)){
      toggle.setAttribute('aria-pressed',String(on))
      toggle.innerHTML=icon(on?'eye':'bypass',15)
      wheel.closest('.wheel').classList.toggle('omit',!on)
    }
    const cross=wheel.querySelector('.cross')
    cross.style.left=50+Math.cos(h)*r+'%';cross.style.top=50-Math.sin(h)*r+'%'
    wheel.setAttribute('aria-valuenow',p[j*2].toFixed(4))
    const hue=$('#hue'+j),amp=$('#amount'+j)
    if(hue!==document.activeElement)hue.value=Math.round(p[j*2+1])%360
    if(amp!==document.activeElement)amp.value=p[j*2].toFixed(4)
    amp.disabled=hue.disabled=!a
  }
  for(const j of [0,1]){
    const bar=$('#toneBar'+j),num=$('#toneValue'+j)
    bar.disabled=num.disabled=!a
    const value=((a?.tone[j]??0)*100).toFixed(1)
    if(bar!==document.activeElement)bar.value=value
    if(num!==document.activeElement)num.value=value
  }
  setText('#toneFold small',(a?.tone.some(Boolean)?a.tone.map(x=>(x>0?'+':'')+nfmt(x*100,1)+'%').join(' / '):''))
  $('#blendMode').value=a?.blend||'opacity'
  $('#blendMode').disabled=!a
  $('#mix').setAttribute('aria-label',a?.blend==='amount'?'参数强度':'图层混合')
  $('#mix').value=a?.mix??100
  $('#mixRead').textContent=(a?.mix??100)+'%'
  $('#mix').disabled=!a
  const saveClip=$('#saveClipRecipe')
  saveClip.hidden=!a?.chosen.length
  if(!saveClip.hidden){
    saveClip.textContent='存入 '+a.chosen.length+' 个选段'
    saveClip.disabled=!hasRecipe(a)
  }
  setText('#wheelsFold small',({custom:'手动',recipe:'选段配方',tone:'分组色调',filmStyle:'电影风格化',adapted:'按照片调整',reference:'色调参考',shared:'共同分色',direct:'画面取色',delta:'同源拟合',off:''})[a?.kind||'off'])
  gradeHint();photo.request()
}
function manual(a,j){if(j!==undefined)a.bypass[j]=false;a.kind=a.grade[0]+a.grade[2]>0||a.tone.some(Boolean)?'custom':'off';photo.before=false}
async function applyGrade(mode){
  const a=S.asset,r=a?.report
  if(!r||stale(a)){tell('请先分析当前选区');return}
  let message='',params=r.model[mode==='shared'?'grade':mode]
  if(mode==='delta'){
    const ref=S.pin?.report
    if(!ref){tell('请先在参考版本完成分析，按 P 固定');return}
    if(ref.request.input.profile!==r.request.input.profile||ref.request.input.range!==r.request.input.range){
      tell('参考与当前画面的输入空间或范围不一致，不能做同源拟合',true);return
    }
    const x=ref.request,y=r.request
    if(!sameArea(x.area,y.area)||x.bars!==y.bars||x.detail!==y.detail||x.mode!==y.mode||x.mode!=='frame'&&x.interval!==y.interval){
      tell('两个版本请使用相同取样框、黑边设置、精度及采样方式',true);return
    }
    if(x.spans.length!==y.spans.length||r.frames.length!==ref.frames.length||r.frames.some((f,i)=>f.range!==ref.frames[i].range)){
      tell('两个版本的选区或帧数不同，请逐段对应采样',true);return
    }
    const before=JSON.stringify([a.grade,a.tone,a.mix,a.blend,a.bypass])
    const grid=report=>report.observations.map(({group,pattern,samples})=>({group,pattern,samples,bands:[]}))
    const pair=await invoke('compare',{a:grid(r),b:grid(ref)})
    if(a!==S.asset||r!==a.report||stale(a)||S.pin?.report!==ref||before!==JSON.stringify([a.grade,a.tone,a.mix,a.blend,a.bypass]))return
    params=pair.grade
    if(!params[0]&&!params[2]){tell('两个版本没有可辨的分色差异，已保留当前配方。');return}
    message='同源拟合 · '+pair.aligned+' / '+pair.pairs+' 帧匹配 · '+pair.samples+' 个位置 · 平均残差 '+nfmt(pair.residual*100,3)+'（OKLab × 100）'
  }
  if(!params)return
  photo.before=false
  change(v=>{v.grade=[...params];v.bypass=[false,false];v.kind=mode})
  if(photo.live)tab('source','photo')
  if(message)tell(message)
  else if(!photo.live)tell('已更新配方 · 按 F 联动 darktable 查看照片')
}
function manageWheels(){
  for(const wheel of $$('.disk')){
    const i=Number(wheel.dataset.wheel),k=i*2
    wheelDraw(wheel.querySelector('canvas'))
    wheel.onpointerdown=e=>{
      const a=S.asset;if(!a||e.button)return
      const before=snapshot(a)
      const box=wheel.getBoundingClientRect()
      const move=v=>{
        const x=(v.clientX-box.left)/box.width-.5,y=.5-(v.clientY-box.top)/box.height
        a.grade[k]=Math.min(.08,Math.hypot(x,y)/.47*.08)
        a.grade[k+1]=(Math.atan2(y,x)*180/Math.PI+360)%360
        manual(a,i);swatchUpdate()
      }
      photo.dragging=true
      move(e);drag(e,move,()=>{commit(a,before);photo.dragging=false;photo.request()})
    }
    wheel.ondblclick=()=>action('zero-'+i)
    wheel.onkeydown=e=>{
      if(!e.key.startsWith('Arrow'))return
      e.preventDefault();e.stopPropagation()
      change(a=>{
        if(['ArrowUp','ArrowDown'].includes(e.key))a.grade[k]=clamp(a.grade[k]+(e.key==='ArrowUp'?.001:-.001),0,.08)
        else a.grade[k+1]=(a.grade[k+1]+(e.key==='ArrowRight'?1:-1)+360)%360
        manual(a,i)
      })
    }
    for(const [prefix,index,max] of [['hue',k+1,360],['amount',k,.08]]){
      const node=$('#'+prefix+i)
      node.onchange=()=>{
        const value=Number(node.value)
        if(!Number.isFinite(value)||value>max||value<0){node.value=S.asset.grade[index];error('输入值超出有效范围');return}
        change(a=>{a.grade[index]=value;manual(a,i)})
      }
      node.onblur=()=>requestAnimationFrame(swatchUpdate)
    }
  }
  let prev
  $('#blendMode').onchange=e=>{
    photo.before=false
    change(a=>{
      a.blend=e.target.value
      if(a.blend==='opacity')a.mix=Math.round(a.mix)
    })
    tell(S.asset.blend==='opacity'?'图层混合 · 在暗房合成原编辑和完整配方':'参数强度 · 同比例缩放色轮、彩度和对比度')
  }
  $('#mix').oninput=e=>{
    const a=S.asset;if(!a)return
    prev??=snapshot(a);photo.dragging=true;photo.before=false;a.mix=Number(e.target.value);swatchUpdate()
  }
  $('#mix').onchange=()=>{commit(S.asset,prev);prev=null;photo.dragging=false;photo.request()}
  $('#mix').ondblclick=()=>change(a=>a.mix=100)
}
function settings(){
  const a=S.asset,z=a?.settings,m=a?.info
  for(const field of ['profile','signal','acceleration','scope','mode','freq','interval','bars','detail']){
    const node=$('#'+field)
    node.disabled=!a||field==='profile'&&!!m?.dolby||field==='signal'&&m?.profile==='dv5'
    if(!a)continue
    if(['bars','detail'].includes(field))node.checked=z[field]
    else node.value=field==='acceleration'?(a.gpu?'gpu':'cpu'):z[field]??a[field]
  }
  $('#scope option[value="clips"]').disabled=!a?.chosen.length
  const multi=z?.scope!=='frame'
  $('.modeField').hidden=!multi;$('#frequency').hidden=!multi||z?.mode!=='dense';$('#spacing').hidden=!multi||z?.mode==='dense'
  const profile=({dv5:'RPU · PQ',sdr:'Rec.709',pq:'HDR · PQ',hlg:'HDR · HLG','601':'BT.601',pal:'BT.601 PAL',unknown:'待确认'})[a?.profile]
  const signal=({full:'全范围',limited:'限幅',unknown:'范围待确认'})[a?.signal]
  setText('#inputNotice',m?.notice&&ready(a)&&!m.dolby?'色彩标签不完整，使用手动指定的解释。':m?.notice||'')
  $('#inputNotice').hidden=!m?.notice
  setText('#sourceInfo',m?(m.dolby?'DV '+m.dolby+' · ':'')+m.format+' · '+m.matrix+' · '+m.transfer:'')
  setText('#sourceFold small',profile||'')
  setText('#sampleFold small',z?({frame:'当前帧',range:'入点至出点',full:'整部影片',clips:'选段 '+a.chosen.length})[z.scope]:'')
  setText('#areaName',!a||a.area.w===1&&a.area.h===1?'全画面':'取样框 '+pct(a.area.w,0)+' × '+pct(a.area.h,0))
  setText('#inspectName',a?.title||'未选择素材')
  setText('#pipeline',m?m.width+' × '+m.height+'  ·  '+nfmt(m.fps,3)+' fps  ·  '+(m.dolby?'DV '+m.dolby+(a.profile==='dv5'?'  ·  ':' 基底  ·  '):'')+profile+'  ·  '+signal+'  →  sRGB':'')
  const meta=m?[
    ['文件',m.name],['路径',m.path],['大小',(m.size/1024**3).toFixed(3)+' GiB'],['编码',m.codec.toUpperCase()+' · '+m.format],
    ['分辨率',m.width+' × '+m.height],['像素宽高比',nfmt(m.sar,4)],['旋转',m.rotate+'°'],
    ['帧率',m.rate+'  ('+nfmt(m.fps,4)+' fps)'],['首帧',nfmt(m.first,6)+' s'],['容器时长',nfmt(m.duration,3)+' s'],
    ['矩阵',m.matrix],['原色',m.primaries],['传递函数',m.transfer],['信号范围',m.range],
    ['杜比视界',m.dolby||'未检测到'],['输入解释',profile+' · '+signal],['显示映射',['pq','hlg','dv5'].includes(a.profile)?'BT.2020 → 线性 → Rec.709 → Mobius → sRGB':'SDR 码值 · sRGB 显示近似'],
    ['标记说明',m.notice||'已识别'],['解码',a.report?.decoder||((a.gpu&&a.info.hw)?'自动 · D3D11':'CPU')],['测色', 'CPU · 16 bit → OKLab'],['视频处理','仅选取首条非封面视频轨，不读取音频或字幕']
  ]:[]
  $('#metadata').innerHTML=m?'<dl>'+meta.map(([k,v])=>`<dt>${esc(k)}</dt><dd>${esc(v)}</dd>`).join('')+'</dl>':''
  planText()
}
function installSettings(){
  for(const key of ['profile','signal','acceleration']){
    $('#'+key).onchange=async e=>{
      const a=S.asset;if(!a)return
      stopAnalysis();player.reset()
      if(key==='acceleration')a.gpu=e.target.value==='gpu'
      else{
        a[key]=e.target.value
        a.report=null;a.reportKey='';a.nearby=null;a.past=[];a.future=[]
        if(a.kind!=='custom'){a.kind='off';a.grade=[0,210,0,40];a.tone=[0,0];a.bypass=[false,false]}
        if(a.thumb){URL.revokeObjectURL(a.thumb);a.thumb=null}
        a.strip.forEach(v=>{URL.revokeObjectURL(v.url);v.img.close()});a.strip=[]
        renderReports()
      }
      dirty();refresh()
      if(ready(a)){await player.seek(a.time);fillStrip()}
    }
  }
  for(const key of ['scope','mode','freq','interval','bars','detail']){
    $('#'+key).onchange=e=>change(a=>{
      let value=e.target.type==='checkbox'?e.target.checked:e.target.value
      if(key==='interval')value=clamp(Number(value)||60,1,86400)
      a.settings[key]=value
      if(key==='scope'&&value==='full'&&a.info.duration>90)a.settings.mode='survey'
      if(key==='scope'&&value==='clips')tab('bin','clips')
    })
  }
}
function refresh(){
  const a=S.asset
  heading();settings();historyButtons();renderBin();swatchUpdate()
  setText('[data-tab="source:view"]',a?(S.pairIndex>=0?'B · ':'电影 · ')+a.title:'电影')
  const ref=$('[data-tab="source:ref"]')
  ref.disabled=!S.pin
  ref.textContent=S.pin?'A · 固定帧':'固定帧'
  ref.title=S.pin?S.pin.title+' · Q 切换':'按 P 固定当前画面'
  setText('[data-tab="bin:project"]','项目 · '+S.project)
  for(const k of ['loop','compare'])active(k,S[k])
  for(const k of ['marker','markIn','markOut','editRange','gotoIn','gotoOut','prev','next','play','pin','addClip','shot','zero','clearArea','loop'])disable(k,!ready(a))
  disable('compare',!S.pin)
  disable('remove',!a)
  disable('export',!ready(a))
  player.timeFields();player.paint();layout()
}
function dialog(title,body,ok='确定',cancelText='',alt=''){
  const node=$('#dialog')
  if(node.open)return Promise.resolve(false)
  node.innerHTML=`<header><h2>${esc(title)}</h2>${btn('closeDialog','关闭','close',16)}</header><div class="dialogBody">${body}</div><div class="dialogFoot">${alt?`<button class="textButton" data-dialog="alt">${esc(alt)}</button><span class="spring"></span>`:''}${cancelText?`<button class="outline" data-dialog="cancel">${esc(cancelText)}</button>`:''}<button class="primary" data-dialog="ok">${esc(ok)}</button></div>`
  node.returnValue=''
  node.showModal()
  const focus=node.querySelector('input[type="text"]')||node.querySelector('[data-dialog=ok]')
  focus.focus();focus.select?.()
  node.onkeydown=e=>{if(e.key==='Enter'&&e.target.matches('input')){e.preventDefault();node.querySelector('[data-dialog=ok]').click()}}
  return new Promise(resolve=>{node.onclose=()=>resolve(node.returnValue==='alt'?'alt':node.returnValue==='ok')})
}
async function promptText(label,initial){
  const ok=await dialog(label,`<input type="text" id="field" value="${esc(initial)}" maxlength="90">`,'确定','取消')
  return ok?$('#field').value.trim():null
}
async function save(kind){
  const project=kind==='ccre',a=S.asset
  if(!project&&!ready(a))return false
  const title=project?S.project:$('#outTitle').value.trim()
  const data=project?serialize():kind==='json'||kind==='csv'?a.report:null
  if(!title)throw Error('名称不能为空')
  const path=await invoke('export_file',{export:{kind,title,data,params:grade(a),tone:tone(a),opacity:opacity(a)}})
  if(!path)return false
  if(project){S.dirty=false;S.project=path.split(/[\\/]/).at(-1).replace(/\.ccre$/i,'');heading()}
  tell('已保存 · '+path)
  return true
}
async function exportDialog(){
  const a=S.asset;if(!ready(a)){sourceRequired();return}
  player.pause()
  const p=grade(a),t=tone(a),adjusted=t.some(Boolean)||opacity(a)!==100
  const formats=[['dtstyle','darktable 样式','RGB 色彩平衡 v5 · darktable 5.8.0',hasRecipe(a)],['cube','3D LUT',adjusted?'分色专用 · 影调或图层混合请用样式':'17³ · sRGB 到 sRGB，近似试色',!adjusted],['json','完整分析记录','帧时间、分布、分色依据与当前配方',!!a.report],['csv','逐帧数据','明度、彩度、时间组与候选切点',!!a.report]]
  const first=formats[0][3]?'dtstyle':a.report?'json':formats[1][3]?'cube':null
  if(!first){
    focusFold('wheelsFold')
    tell(!a.mix?'先调高配方比例，或完成分析后导出数据':'请先调整色轮或照片影调，或完成分析后导出数据')
    return
  }
  const body=`<p>${esc(a.title)}</p><input type="text" id="outTitle" maxlength="72" value="${esc('CCRE '+a.title.replace(/\.[^.]+$/,'').slice(0,28)+' '+tc(a.start,a.info.fps).replaceAll(':','-'))}">
    ${formats.map(([k,title,desc,enabled])=>`<label class="format"><input type="radio" name="output" value="${k}" ${enabled?'':'disabled'} ${k===first?'checked':''}><span><strong>${title}　.${k}</strong><small>${desc}</small></span></label>`).join('')}
    <p class="hint">阴影 ${nfmt(p[0],4)} / ${nfmt(p[1],1)}°　高光 ${nfmt(p[2],4)} / ${nfmt(p[3],1)}°<br>全局彩度 ${nfmt(t[0]*100,1)}%　对比度 ${nfmt(t[1]*100,1)}%　混合 ${opacity(a)}%</p>
    ${stale(a)?'<p class="warning">JSON 和 CSV 使用上次分析的范围。</p>':''}
    ${formats[0][3]?'<p class="hint">样式只保存这层调色。照片已有 RGB 色彩平衡时，套用顺序可能改变效果。要保留当前顺序，请在照片页创建暗房版本。</p>':'<p class="hint">当前没有生效的调色。提高比例并调整色轮、彩度或对比度后可导出样式。</p>'}`
  if(await dialog('导出',body,'另存为…','取消'))await save($('input[name=output]:checked').value)
}

function help(){
  return dialog('CCRE  ·  使用与快捷键',`<div class="guide"><h3>从一段影片开始</h3><p>拖入本地视频。色彩标签缺失时，在输入色彩中确认解释。按 X 从播放头逐帧寻找前后硬切，或按 I 和 O 设置包含当前画面的起止点。镜头定位检查完整画面，先向两侧各找 30 秒。如果没找齐，在同一帧再按 X 可继续查找，最远 2 分钟。按 Esc 取消，原选区保留。用 Ctrl+Enter 保存选段。按住 Ctrl 多选。Shift 连选，搜索时只选中可见项。按 Ctrl+G 输入精确时间，包含起点，不含结束边界。点“分析选区”后，可以回看代表帧与分组依据。</p>
  <h3>电影风格化</h3><p>在取样设置中选“整部影片”并分析，或只分析选定的范围。选择低、中、高，分别偏重稳定偏色、平衡光色与场景、突出场景配色。三档分别计算色轮、彩度与对比度。按 F 连接暗房，可用“按照片调整 · Beta”结合当前照片的原有色调重新试配。用 Ctrl+Z 回到原档，最终效果请以照片为准。</p><h3>用相似色调试色或找镜头</h3><p>分析后打开“色调与代表帧”。在 darktable 照片页，点“相似色调”的缩略图或名称，即可在当前照片上切换电影风格。右侧“电影风格化”的来源和下方高亮会同步。沿用已选档位和混合比例，首次未选档时使用中档。选回整个分析范围可取消分组选择。拉帘和缩放保持原样。</p><p>在电影页，点缩略图回到代表画面，点左右箭头逐处定位。每个时间组保留一个跳转位置，按 X 再找镜头的实际边界。点“用这组色调”只更新色轮，原有的选区和分析结果不变。分色依据不足时，点“设为影调目标”可选用这组的彩度和明暗跨度，保留色轮。相似色调可能来自不同的场景。</p><h3>分别查看阴影与高光</h3><p>点色轮名称旁的眼睛可暂时关闭该端，数值保留。预览、创建暗房版本和导出只使用当前启用的部分。再次点击或编辑色轮即可恢复。点色轮名称或双击圆盘将这一端归零。</p><h3>四种提取方式</h3><p>色调参考根据不同亮度和局部纹理的颜色变化提供试色起点，短镜头会自动减量。它仍可能带入环境光和道具颜色。共同分色先在画面局部比较明暗，再检查至少四组不同画面的方向是否一致。画面取色包含素材本色。它们都用于建立可编辑的参考配方。按 P 固定已分析的参考版本，再对同一画面的另一版本做同样设置的取样，可尝试同源拟合。拟合方向是参考版本到当前版本。它会核对帧的亮度结构，不能证明两个版本来自同一底片。</p>
  <h3>彩度与对比度</h3><p>在“照片影调”调整全局彩度与对比度。连上照片后可选整段或一种相似色调，点“按照片试配”。程序会实际显影并比较平均彩度和明暗跨度。若改善不足或近黑、亮部截断增加过多，保留现值。原有色轮不变。色轮下的“混合”调节暗房图层的不透明度。少量试色时，优先用混合。改为“强度”会按比例缩小各个参数，深色和鲜艳区域仍可能因启用模块而变化。两种方式都可以撤销、存入工程或导出为样式。</p><h3>选段配方</h3><p>选择存好的片段，调好色轮后点“存入选段”。点缩略图左上角的“配方”即可调出，播放头和当前照片保持不变。选择片段本身不会覆盖正在编辑的配方。配方随工程保存，可撤销。</p><h3>暗房联动</h3><p>用 F 切到照片，从 CCRE 启动 darktable 并在暗房选中照片。已有编辑会保留。临时预览由 darktable 渲染，电影始终显示原画。通过“原编辑”切换查看。点“拉帘对比”，先左右拖动，再点改为上下拖动，第三次点击关闭对比。左边或上边是原编辑。双击分界线可居中。关闭对比后可确认创建新版本。导出的 .cube 仅适用于 sRGB 近似转换。</p>
  <h3>键盘</h3><dl>${[['Space','播放或暂停'],['J / K / L','倒放、停止、正放，重复按加速'],['← / →','前后逐帧，Shift 移动 5 帧'],['↑ / ↓','前后标记、片段边界或切点'],['I / O','设入点与出点，Shift 跳转'],['Shift + 拖动','在时间轴上选择范围'],['滚轮 / 中键拖动','缩放、平移时间轴'],['M / P / Q','标记、固定、切换参考'],['X / F','选中镜头、切换电影与照片'],['R / D','框选、取色'],['± / \\','缩放时间轴、适配完整时长'],['反引号','最大化当前面板'],['Ctrl+S / Ctrl+M','保存工程、导出'],['Ctrl+Z / Ctrl+Shift+Z','撤销、重做']].map(([k,v])=>`<dt>${k}</dt><dd>${v}</dd>`).join('')}</dl>
  <p class="hint">帧时间以显示时间戳为准。时间码按标称帧率以非丢帧方式显示，秒数输入按实际时间定位。处理视频首轨，无声音。</p></div>`,'关闭')
}
function menu(name,x,y){
  const a=S.asset
  const file=[['new','新建项目','Ctrl+N'],['open','打开工程…','Ctrl+O'],['save','保存工程…','Ctrl+S'],null,['import','导入视频…','Ctrl+I'],['photo','电影与暗房','F'],['export','导出…','Ctrl+M'],null,['exit','退出','Alt+F4']]
  const edit=[['undo','撤销','Ctrl+Z'],['redo','重做','Ctrl+Shift+Z'],null,['rename','重命名选中项'],['remove','移除所选项','Delete'],['projectName','重命名项目']]
  const recipes=[['storeRecipe','将配方存入所选片段'],['loadRecipe','调出选段配方'],['clearRecipe','移除选段配方']]
  const recipeSelected=a?.chosen.length===1&&a.clips.find(c=>c.id===a.chosen[0])?.recipe
  const canStore=a?.chosen.length&&hasRecipe(a)
  const canClear=a?.chosen.length&&a.clips.some(c=>c.recipe&&a.chosen.includes(c.id))
  const clip=[['markIn','标记入点','I'],['markOut','标记出点','O'],['editRange','精确选段…','Ctrl+G'],['clearMarks','清除入出点','Ctrl+Shift+X'],['shot','选中镜头','X'],['addClip','保存选段','Ctrl+Enter'],['allClips','选择全部片段'],null,...recipes,null,['analyze','分析选区'],['crop','框选取样范围','R'],['clearArea','重置取样范围']]
  const seq=[['play','播放 / 暂停','Space'],['reverse','向后播放','J'],['forward','向前播放','L'],['loop','循环播放选区','',S.loop],null,['fit','显示整部影片','\\'],['zoomRange','缩放至选区'],['refreshThumbs','刷新可见区缩略图']]
  const mark=[['marker','添加标记','M'],['prevMark','上一处边界','↑'],['nextMark','下一处边界','↓'],['clearMarker','移除当前标记'],null,['shotMarks','切点候选转为标记'],['marks','查看全部标记']]
  const layoutMenu=[['scopes','示波器'],['analysisPage','色彩分析'],['evidence','测量依据'],['timelinePage','时间轴'],['frames','色调与代表帧'],['maximize','最大化当前面板','~'],['resetLayout','重置布局']]
  const view=[['pin','固定当前参考','P'],['compare','切换固定帧','Q',S.compare],['clearRef','释放参考'],null,['photo','电影与暗房','F',photo.on],['scopes','示波器'],['fitMonitors','适合窗口'],['maximize','最大化当前面板','~']]
  const bin=[['import','导入视频…','Ctrl+I'],['shot','选中镜头','X'],['addClip','保存选段','Ctrl+Enter'],['allClips','选择全部片段'],...(S.tab.bin==='clips'?[null,...recipes,null]:[]),['rename','重命名'],['remove','从项目移除','Delete'],null,['binGrid','图标视图','',S.binView==='grid'],['binList','列表视图','',S.binView==='list']]
  const list=({main0:file,main1:edit,main2:clip,main3:seq,main4:mark,main5:layoutMenu,main6:[['help','使用和快捷键','F1'],['about','关于 CCRE']],bin,sequence:seq,view,source:[['sourcePage','电影原画'],['metaPage','元数据'],null,...view],inspector:[['colorPage','颜色'],['evidence','测量依据'],['analysisPage','色彩分析'],null,['zero','复位配方'],['export','导出…','Ctrl+M'],['maximize','最大化当前面板','~']]})[name]
  if(!list)return
  const layer=$('#menuLayer')
  layer.innerHTML='<div class="popup" role="menu">'+list.map(v=>{
    if(!v)return '<hr>'
    const [cmd,label,key,check]=v
    const off=cmd==='storeRecipe'&&!canStore||cmd==='loadRecipe'&&!recipeSelected||cmd==='clearRecipe'&&!canClear||!a&&['play','markIn','markOut','analyze','previous','next','remove','save','rename','export','pin','addClip','marker','forward','reverse'].includes(cmd)||cmd==='undo'&&!a?.past.length||cmd==='redo'&&!a?.future.length||['compare','clearRef'].includes(cmd)&&!S.pin
    return `<button role="menuitem" class="menuOption" data-action="${cmd}" ${off?'disabled':''}><span class="tick">${check?icon('check',13):''}</span>${label}<small>${key||''}</small></button>`
  }).join('')+'</div>'
  const p=$('.popup');p.style.left=clamp(x,4,innerWidth-p.offsetWidth-5)+'px';p.style.top=clamp(y,4,innerHeight-p.offsetHeight-5)+'px'
}
function hideMenu(){$('#menuLayer').replaceChildren()}
async function toneAction(cmd,node){
  const a=S.asset,card=node.closest('[data-tone]'),group=a?.report?.tones?.[Number(card?.dataset.tone)]
  if(!group||!ready(a))return
  const source=Number(card.dataset.tone)
  if(photo.on&&cmd==='toneAnchor'){
    if(S.max==='sequence')maximize('sequence')
    selectStyle(source)
    return
  }
  if(cmd==='useTone'||cmd==='aimTone'){
    if(stale(a)){tell('选区或设置已变化，请重新分析');return}
    $('#balanceSource').value=card.dataset.tone
    const choice={seq:a.reportSeq,source,level:styleChoice(a)?.level}
    if(cmd==='aimTone'){
      a.styleChoice=choice
      updateTarget(a,false)
      photo.fitStatus()
      if(S.max==='sequence')maximize('sequence')
      if(photo.live)tab('source','photo')
      focusFold('toneFold')
      tell('已选影调目标 · 保留色轮 · '+(photo.live?'点“按照片试配”查看效果':'按 F 连接暗房照片'))
    }else if(group.reference){
      photo.before=false
      change(v=>{v.styleChoice=choice;v.grade=[...group.reference];v.bypass=[false,false];v.kind='tone'})
      if(photo.live){
        if(S.max==='sequence')maximize('sequence')
        tab('source','photo')
      }
      else tell('已取用'+card.querySelector('strong').textContent+'的色调参考 · 按 F 在照片上试色')
    }
  }else{
    const stops=group.stops
    const i=cmd==='toneAnchor'?stops.indexOf(group.anchor):(Number(card.dataset.stop)+(cmd==='toneNext'?1:-1)+stops.length)%stops.length
    card.dataset.stop=i
    card.querySelector('.toneCount').textContent=(i+1)+'/'+stops.length
    if(S.max==='sequence')maximize('sequence')
    player.pause()
    if(S.tab.source!=='view')tab('source','view')
    await player.seek(a.report.frames[stops[i]].time)
    if(a!==S.asset||!card.isConnected||Number(card.dataset.stop)!==i)return
  }
  if(!photo.on)for(const tile of $$('.toneCard'))tile.classList.toggle('picked',tile===card)
}
async function action(cmd,node){
  if(cmd.startsWith('menu-')){
    const box=node.getBoundingClientRect()
    menu(cmd.slice(5),box.left,box.bottom+2);return
  }
  const a=S.asset
  switch(cmd){
    case 'new':if(await canLeave())clearAll();break
    case 'open':{const [p]=await invoke('pick',{kind:'project'});if(p)await openProject(p);break}
    case 'save':await save('ccre');break
    case 'import':player.pause();await importPaths(await invoke('pick',{kind:'video'}));break
    case 'photo':tab('source',photo.on?'view':'photo');break
    case 'connect':await photo.connect();break
    case 'disconnect':await photo.disconnect();status('联动已断开，darktable 可继续使用');break
    case 'sync':await photo.sync();break
    case 'applyPhoto':await photo.apply();break
    case 'baseline':photo.toggle();break
    case 'wipe':photo.wipe();break
    case 'projectName':{const v=await promptText('项目名称',S.project);if(v){S.project=v;dirty();refresh()}break}
    case 'export':await exportDialog();break
    case 'exit':await win.close();break
    case 'help':help();break
    case 'about':dialog('关于 CCRE',`<div class="guide"><img src="filmcurve.ico" width="64" height="64" alt="CCRE"><p>CCRE ${esc(boot.version)}　·　Windows x64</p><p>本机电影色彩分析与 darktable 暗房联动。解码使用独立的 FFmpeg 进程，许可信息见随附文件。</p><p>分析使用显示空间 OKLab。HDR 转换为固定 SDR 参照。强色物体、场景照明与原始调色可产生相似分布。配方表示参考效果。</p></div>`,'关闭');break
    case 'closeDialog':$('#dialog').close();break
    case 'maximize':maximize(S.panel);break
    case 'resetLayout':for(const p of ['right','bin','row'])ROOT.style.removeProperty('--'+(p==='right'?'side':p));localStorage.removeItem('layout');if(S.max)maximize(S.max);layout();break
    case 'binList':case 'binGrid':S.binView=cmd==='binList'?'list':'grid';renderBin();break
    case 'toneAnchor':case 'toneBack':case 'toneNext':case 'useTone':case 'aimTone':await toneAction(cmd,node);break
    case 'frames':tab('sequence','frames');break
    case 'timelinePage':tab('sequence','timeline');break
    case 'sourcePage':tab('source','view');break
    case 'scopes':tab('source','scopes');break
    case 'metaPage':tab('source','data');break
    case 'colorPage':tab('inspector','color');break
    case 'evidence':tab('inspector','evidence');break
    case 'analysisPage':tab('source','report');break
    case 'marks':tab('bin','marks');break
    case 'buildPairs':{
      const data=buildPairs(S)
      if(!data.length){tell('需要至少两个有效时间组，请先完成分析。');break}
      if(S.pairs.length&&!await dialog('更新对照','<p>用当前素材已完成的分析替换现有对照列表？已保存的文件保持原样。</p>','更新','取消'))break
      S.pairs=data;S.purpose='';S.pairIndex=-1;dirty();renderBin();tell('已生成 '+data.length+' 组对照');break
    }
    case 'undo':case 'redo':undo(cmd==='redo');break
    case 'clearRef':S.pin?.img.close();S.pin=null;S.pairIndex=-1;tab('source','view');refresh();break
    case 'pin':if(S.tab.source==='view'&&player.frame){player.pause();S.pairIndex=-1;await player.pin()}else tell('请在电影原画上固定参考帧');break
    case 'compare':if(S.pin){tab('source',S.compare?'view':'ref');refresh()}else tell('按 P 固定参考帧');break
    case 'loop':{
      S.loop=!S.loop
      active('loop',S.loop)
      if(S.speed)player.play(S.speed)
      player.paint();break
    }
    case 'fitMonitors':player.fit();break
    case 'clearArea':changeArea(fullArea());break
    case 'crop':case 'picker':setTool(S.tool===cmd?'select':cmd);break
    case 'marker':addMarker();break
    case 'addClip':addClip();break
    case 'allClips':if(!a?.clips.length){tell('请先保存选段');break}change(v=>{v.chosen=v.clips.map(z=>z.id);v.settings.scope='clips'});tab('bin','clips');break
    case 'clearMarker':change(v=>v.marks=v.marks.filter(m=>Math.abs(m.time-v.time)>=.000002));break
    case 'shot':await selectShot();break
    case 'shotMarks':shotMarks();break
    case 'storeRecipe':updateClipRecipe();break
    case 'clearRecipe':updateClipRecipe(true);break
    case 'loadRecipe':recallClipRecipe(node?.dataset.clip?Number(node.dataset.clip):undefined);break
    case 'editRange':await editRange();break
    case 'markIn':case 'markOut':await mark(cmd==='markIn');break
    case 'clearMarks':change(v=>{v.start=0;v.end=v.info.duration;v.chosen=[];v.settings.scope='range';if(v.end>90)v.settings.mode='survey'});break
    case 'remove':await remove();break
    case 'rename':if(a){if(S.tab.bin==='project')return action('projectName');await renameClip(S.tab.bin==='marks'?a.marks.find(m=>m.id===S.selected):a.clips.find(c=>c.id===a.chosen.at(-1)))}break
    case 'prevMark':case 'nextMark':snapCut(cmd==='prevMark'?-1:1);break
    case 'gotoIn':if(a)await player.seek(a.start);break
    case 'gotoOut':if(a)await player.seek(a.end,false,-1);break
    case 'play':if(S.speed)player.pause();else player.play();break
    case 'pause':player.pause();break
    case 'forward':player.play(S.speed>0?Math.min(4,S.speed*2):1);break
    case 'reverse':player.play(S.speed<0?Math.max(-4,S.speed*2):-1);break
    case 'prev':case 'next':await player.step(cmd==='prev'?-1:1);break
    case 'plus':case 'minus':timeline.zoom(cmd==='plus'?1.6:.625);break
    case 'fit':if(a)timeline.set(0,a.info.duration);break
    case 'zoomRange':if(a){const pad=Math.min(a.start,(a.end-a.start)*.08);timeline.set(a.start-pad,a.end+pad);setTimeout(fillStrip,80)}break
    case 'refreshThumbs':fillStrip();break
    case 'analyze':await analyze();break
    case 'reference':case 'shared':case 'direct':case 'delta':await applyGrade(cmd);break
    case 'style-0':case 'style-1':case 'style-2':
      selectStyle(Number($('#styleSource').value),Number(cmd.at(-1)))
      break
    case 'fitStyle':{
      const style=updateStyle(a,!a?.report||!!stale(a))
      await photo.fit(style,()=>!stale(a),look=>setStyle(look,true),true)
      break
    }
    case 'fitTone':
      await photo.fit(chosenTarget(a),()=>!stale(a),settings=>change(v=>{v.tone=settings;manual(v)}));break
    case 'reset-tone-0':case 'reset-tone-1':
      change(v=>{v.tone[Number(cmd.at(-1))]=0;manual(v)});break
    case 'enable-0':case 'enable-1':{
      const j=Number(cmd.at(-1))
      photo.before=false
      change(v=>{v.bypass[j]=!v.bypass[j]})
      break
    }
    case 'zero':case 'zero-0':case 'zero-1':change(v=>{
      if(cmd==='zero'){v.grade=[0,210,0,40];v.tone=[0,0];v.mix=100;v.bypass=[false,false];manual(v)}
      else{const j=Number(cmd.at(-1));v.grade[j*2]=0;manual(v,j)}
    });break
  }
}

function shortcuts(e){
  if($('#dialog').open||S.load)return
  if(e.key==='Escape'){
    if($('.popup'))hideMenu()
    else if(S.task?.shot)stopAnalysis()
    else if(e.target.matches('input,select'))e.target.blur()
    else if(S.max)maximize(S.max)
    else if(S.task)stopAnalysis()
    else setTool('select')
    return
  }
  if(e.isComposing||e.target.matches('input:not([type=range]):not([type=checkbox]),textarea,select'))return
  const key=e.key.toLowerCase()
  const ctrl=e.ctrlKey||e.metaKey
  const map=ctrl?{g:'editRange',o:'open',i:'import',n:'new',s:'save',m:'export',z:e.shiftKey?'redo':'undo',y:'redo',enter:'addClip',x:e.shiftKey?'clearMarks':null,a:S.tab.bin==='clips'?'allClips':null}:
    {' ':'play',j:'reverse',k:'pause',l:'forward',i:e.shiftKey?'gotoIn':'markIn',o:e.shiftKey?'gotoOut':'markOut',m:'marker',r:'crop',d:'picker',p:'pin',q:'compare',x:'shot',f:'photo',
    arrowleft:'prev',arrowright:'next',arrowup:'prevMark',arrowdown:'nextMark',delete:'remove',backspace:'remove',f1:'help',f2:'rename','\\':'fit','+':'plus','=':'plus','-':'minus','~':'maximize','\x60':'maximize'}
  const cmd=map[key]
  if(!cmd||e.altKey)return
  e.preventDefault();hideMenu()
  if(e.repeat&&!['prev','next','plus','minus'].includes(cmd))return
  if(e.shiftKey&&S.asset&&['prev','next'].includes(cmd)){
    player.step(cmd==='next'?5:-5).catch(error);return
  }
  action(cmd).catch(error)
}
function installSplitters(){
  const key={right:'--side',row:'--row',bin:'--bin'}
  try{
    const layout=JSON.parse(localStorage.getItem('layout')||'{}')
    for(const prop of Object.values(key))if(typeof layout[prop]==='string'&&/^[\d.]+(%|px)$/.test(layout[prop]))ROOT.style.setProperty(prop,layout[prop])
  }catch{}
  const persist=()=>localStorage.setItem('layout',JSON.stringify(Object.fromEntries(Object.values(key).map(k=>[k,ROOT.style.getPropertyValue(k)]))))
  for(const el of $$('.splitter')){
    const k=el.dataset.split
    el.onpointerdown=e=>{
      const box=el.parentElement.getBoundingClientRect()
      el.classList.add('dragging')
      drag(e,v=>{
        let value
        if(k==='right')value=clamp(box.right-v.clientX,264,Math.min(475,box.width*.39))+'px'
        if(k==='bin')value=clamp(v.clientX-box.left,205,Math.min(box.width-360,box.width*.5))/box.width*100+'%'
        if(k==='row')value=clamp(v.clientY-box.top,255,box.height-181)/box.height*100+'%'
        ROOT.style.setProperty(key[k],value)
      },()=>{el.classList.remove('dragging');persist()})
    }
    el.ondblclick=()=>{ROOT.style.removeProperty(key[k]);persist()}
  }
}
function install(){
  installSplitters();installSettings();manageWheels();installTone()
  const obs=new ResizeObserver(layout)
  for(const el of $$('.panel,#trackWrap,#srcStage'))obs.observe(el)
  document.addEventListener('keydown',shortcuts)
  document.addEventListener('pointerdown',e=>{
    if(!e.target.closest('.popup'))hideMenu()
    const panel=e.target.closest('[data-panel]')
    if(panel)focus(panel.dataset.panel)
  })
  document.addEventListener('contextmenu',e=>{
    if(e.target.matches('input,textarea'))return
    e.preventDefault()
    const panel=e.target.closest('[data-panel]')
    if(panel){
      const v=e.target.closest('[data-item]')
      if(v&&!v.classList.contains('selected'))binItem(e)
      menu(panel.id,e.clientX,e.clientY)
    }
  })
  document.addEventListener('click',async e=>{
    const target=e.target.closest('button,[data-time],[data-item],[data-pair]')
    if(!target||target.disabled)return
    const d=target.dataset
    try{
      if(d.dialog){$('#dialog').close(d.dialog);return}
      if(d.action){hideMenu();await action(d.action,target);return}
      if(d.tab){tab(...d.tab.split(':'));return}
      if(d.fold){toggleFold(d.fold);return}
      if(d.copy){copy(d.copy);return}
      if(d.time!=null){
        if(S.max&&S.max!=='source')maximize(S.max)
        player.pause();if(S.tab.source!=='view')tab('source','view')
        await player.seek(Number(d.time));return
      }
      if(d.item){await binItem(e);return}
      if(d.pair||d.reverse){await showPair(Number(d.pair??d.reverse),d.reverse!=null);return}
    }catch(e){error(e)}
  })
  for(const t of $$('.tabs'))t.ondblclick=e=>{if(!e.target.closest('.more'))maximize(t.parentElement.id)}
  $('#items').ondblclick=e=>{
    if(e.target.closest('button'))return
    if(!e.target.closest('[data-item]')&&S.tab.bin==='project')action('import').catch(error)
    else if(S.tab.bin!=='project')action('rename').catch(error)
  }
  $('#filter').oninput=renderBin
  $('#tileSize').oninput=e=>$('#items').style.setProperty('--tile',e.target.value+'px')
  for(const node of $$('.position')){
    node.onfocus=()=>{player.pause();node.select()}
    node.onkeydown=e=>{
      if(e.key!=='Enter'||!S.asset||node.readOnly)return
      const a=S.asset,time=parseTime(node.value.trim(),a.info.fps)
      if(!Number.isFinite(time)||time<0||time>a.info.duration+.01){tell('时间超出素材范围，请输入秒数或 HH:MM:SS:FF',true);return}
      e.preventDefault();node.blur();player.seek(time)
    }
    node.onblur=()=>requestAnimationFrame(()=>player.timeFields())
  }
  window.addEventListener('blur',hideMenu)
}
async function init(){
  install();renderReports();refresh();setTool('select')
  boot=await invoke('bootstrap')
  await window.__TAURI__.webview.getCurrentWebview().onDragDropEvent(e=>{
    const d=e.payload
    $('#dropMask').hidden=!['over','enter'].includes(d.type)
    if(d.type==='drop')importPaths(d.paths).catch(error)
  })
  await win.onCloseRequested(async e=>{
    e.preventDefault()
    if($('#dialog').open)return
    if(S.load){tell('正在载入素材，请稍候');return}
    if(photo.applying){tell('请等待 darktable 返回新版本的创建结果');return}
    if(await canLeave()){player.reset();stopAnalysis();await photo.disconnect().catch(error);await win.destroy()}
  })
  if(!boot.decoder){tell('未找到 ffmpeg.exe，请检查程序目录',true);return}
  if(boot.args.length)await importPaths(boot.args)
  else status('就绪 · 将视频拖入项目面板')
  focus('sequence')
}
init().catch(error)
