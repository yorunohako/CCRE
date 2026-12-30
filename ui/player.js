import {$,$$,clamp,tc,drag,icon,hex} from './icons.js'
import {draw,areaFit,scopes} from './graphics.js'
const {invoke,Channel}=window.__TAURI__.core
let serial=Date.now()*100
export const token=()=>serial=Math.max(serial+1,Date.now()*100)
export const cancel=(lane,seq)=>seq&&invoke('cancel',{lane,seq}).catch(()=>{})
export const ready=a=>a&&a.profile!=='unknown'&&a.signal!=='unknown'
// Film estimates stay separate. Overall amount controls every active adjustment.
export const scaled=(values,mix)=>values.map(v=>v*mix/100)
export const amount=a=>a.blend==='opacity'&&a.mix>0?100:a.mix
export const opacity=a=>a?.blend==='opacity'?a.mix:100
export const tone=a=>a?scaled(a.tone,amount(a)):[0,0]
export const grade=a=>a?[a.bypass[0]?0:a.grade[0]*amount(a)/100,a.grade[1],a.bypass[1]?0:a.grade[2]*amount(a)/100,a.grade[3]]:[0,0,0,0]
export const input=(a,preview=false)=>({id:a.info.id,profile:a.profile,range:a.signal,gpu:!!(a.gpu&&a.info.hw&&(!preview||a.info.format.includes('10')||a.info.width>=2700))})
export function packet(bytes){
  const buf=bytes instanceof ArrayBuffer?bytes:new Uint8Array(bytes).buffer
  const data=new DataView(buf)
  return {time:data.getFloat64(0,true),gpu:!!data.getUint8(8),fallback:!!data.getUint8(9),blob:new Blob([buf.slice(16)],{type:data.getUint8(16)===66?'image/bmp':'image/jpeg'})}
}
async function bitmap(bytes){
  const d=packet(bytes)
  return {...d,img:await createImageBitmap(d.blob)}
}
export class Player{
  constructor(state,actions){
    this.s=state;this.a=actions
    this.frame=null;this.photo=null;this.pan=[0,0]
    this.epoch=0;this.thumbEpoch=0;this.buffer=[];this.stepEpoch=0
    this.install()
  }
  pause(){
    const s=this.s
    cancel('play',this.playId)
    this.playId=0;s.speed=0
    this.waiting=null
    this.playButtons()
  }
  cancelSeek(){
    clearTimeout(this.debounce);clearTimeout(this.busy)
    cancel('seek',this.seekId)
    this.seekId=0
    $$('.busy').forEach(v=>v.hidden=true)
  }
  stopBuffer(clear=false){
    clearTimeout(this.primeTimer)
    cancel('neighbors',this.prefetch)
    this.prefetch=0
    if(clear)this.buffer=[]
  }
  cached(time,dir=0){
    const i=this.buffer.findIndex(f=>Math.abs(f.time-time)<.000002)
    return i<0?null:this.buffer[i+dir]
  }
  prime(delay=230){
    clearTimeout(this.primeTimer)
    const a=this.s.asset
    if(!ready(a)||!this.frame||this.s.speed||this.s.task)return
    const time=this.frame.time
    const i=this.buffer.findIndex(v=>Math.abs(v.time-time)<.000002)
    if(i>=0&&(i>=6||this.buffer[0].time<=a.info.first+.001)&&(i+6<this.buffer.length||this.buffer.at(-1).time>=a.info.duration-1.1/a.info.fps))return
    this.primeTimer=setTimeout(async()=>{
      if(this.s.asset!==a||this.s.speed||this.s.task||this.seekId)return
      this.stopBuffer()
      const seq=this.prefetch=token(),frames=new Channel()
      const data=[]
      frames.onmessage=bytes=>{
        if(seq!==this.prefetch)return
        const v=packet(bytes)
        if(!data.length||data.at(-1).time<v.time)data.push(v)
        if(data.length>1&&data[0].time<=time&&data.at(-1).time>=time)this.buffer=data
      }
      try{
        await invoke('neighbors',{input:input(a,true),time,seq,frames})
        if(this.prefetch===seq&&data.length)this.buffer=data
      }catch(e){
        if(this.prefetch===seq&&String(e)!=='已取消')this.a.status('邻帧预读不可用，已切回按需解码')
      }
    },delay)
  }
  stopThumb(){this.thumbEpoch++;cancel('thumb',this.thumbId);this.thumbId=0}
  reset(){
    this.pause();this.cancelSeek();this.stopThumb();this.stopBuffer(true);this.stepEpoch++
    this.epoch++;this.frame?.img.close();this.frame=null
    this.fit()
    this.paint();this.timeFields()
  }
  fit(){
    this.pan=[0,0]
    $('#srcZoom').value='1'
    this.surface()
  }
  playButtons(){
    $$('[data-action="play"]').forEach(b=>{b.innerHTML=icon(this.s.speed?'stop':'play');b.classList.toggle('active',!!this.s.speed)})
  }
  rememberOut(a,boundary,last){
    if(a.outFrames.size>=512&&!a.outFrames.has(boundary))a.outFrames.delete(a.outFrames.keys().next().value)
    a.outFrames.set(boundary,last)
  }
  timeFields(){
    const s=this.s,a=s.asset
    const value=tc(a?.time||0,a?.info.fps)
    const src=s.compare&&s.pin?tc(s.pin.time,s.pin.info.fps):value
    for(const id of ['srcTc','timelineTc']){
      const node=$('#'+id)
      if(node!==document.activeElement)node.value=id==='srcTc'?src:value
    }
    $('#srcTc').readOnly=s.compare
    const len=a?tc(a.end-a.start,a.info.fps):'00:00:00:00'
    $('#srcDuration').textContent=s.compare&&s.pin?tc(s.pin.info.duration,s.pin.info.fps):len
    if(a?.settings.scope==='frame'&&!s.speed)this.a.frameMoved()
    const note=$('#rangeNote')
    const last=a?.outFrames.get(a.end)
    note.textContent=a?(a.variableRate
      ?a.start.toFixed(4)+' s  –  '+(last??a.end).toFixed(4)+' s'+(last==null?'（不含）':'')
      :tc(a.start,a.info.fps)+'  –  '+tc(Math.max(a.start,last??a.end-1/a.info.fps),a.info.fps)):''
    note.title=a?'单击精确选段 · Ctrl+G。时间戳 ['+a.start.toFixed(6)+', '+a.end.toFixed(6)+') 秒，包含入点，不含右边界':''
    const display=s.compare&&s.pin?s.pin:a
    $('#srcTc').title=display?'实际时间戳 '+display.time.toFixed(6)+' 秒。时间码按标称帧率显示。':''
    $('#timelineTc').title=a?'实际时间戳 '+a.time.toFixed(6)+' 秒。时间码按标称帧率显示。':''
    this.a.timeline.request()
  }
  image(){
    if(this.s.tab.source==='photo')return this.photo?.image
    return this.s.compare&&this.s.pin?this.s.pin.img:this.frame?.img
  }
  surface(){
    const img=this.image()
    if(img)areaFit('src',img.width/img.height,Number($('#srcZoom').value),...this.pan)
    const area=this.s.asset?.area,roi=$('#roi')
    roi.hidden=!area||area.w===1&&area.h===1||this.s.tab.source!=='view'
    if(area&&!roi.hidden)Object.assign(roi.style,{left:area.x*100+'%',top:area.y*100+'%',width:area.w*100+'%',height:area.h*100+'%'})
  }
  paint(){
    const s=this.s,photo=s.tab.source==='photo',ref=s.compare&&s.pin
    const frame=this.frame,img=this.image()
    const cv=$('#srcCanvas')
    if(img)draw(cv,img)
    else cv.width=0
    const wiping=photo&&img&&this.photo.overlay(cv)
    if(!wiping)$('#wipeKnob').hidden=true
    $('#srcSurface').hidden=!img
    $('#srcEmpty').hidden=photo||!!img
    $('#photoEmpty').hidden=!photo||!!img
    $('#filmTools').hidden=photo
    for(const id of ['srcTc','quality','srcDuration'])$('#'+id).hidden=photo
    for(const id of ['photoTools','photoTiming','photoName'])$('#'+id).hidden=!photo
    this.surface()
    const tag=wiping||(photo?this.photo?.tag:ref?'A   ·   '+ref.title:s.pairIndex>=0?'B   ·   '+(s.asset?.title||''):s.speed&&s.speed!==1?s.speed+'×':'')
    $('#srcTag').hidden=!tag||!img;$('#srcTag').textContent=tag||''
    $('#srcRead').textContent=photo?this.photo?.caption||'':ref?'固定参考  ·  Q 返回电影':s.pin?'电影原画  ·  Q 切换参考':img?'电影原画':''
    $('#engine').textContent=photo?this.photo?.engine||'darktable':ref?'参考帧':!frame?'':'监视器 · '+(frame.gpu?'D3D11':frame.fallback?'CPU 回退':'CPU')+(s.asset?.profile==='dv5'?'  ·  RPU':'')
    this.scope()
  }
  scope(){
    if(this.s.tab.source!=='scopes')return
    if(this.s.speed&&performance.now()-(this.lastScope||0)<110)return
    this.lastScope=performance.now()
    const v=$('#scopeInput').value
    const source=v==='photo'?this.photo?.image:v==='ref'?this.s.pin?.img:this.frame?.img
    scopes($('#scopes'),source,$('#scopeKind').value)
  }
  revealFilm(){
    if(['ref','photo','report','data'].includes(this.s.tab.source))this.a.showFilm()
  }
  setFrame(frame){
    const a=this.s.asset
    if(!a){frame.img.close();return}
    this.frame?.img.close();this.frame=frame
    a.time=frame.time
    this.a.timeline.follow()
    this.timeFields()
    this.paint()
    if(!a.thumb){
      a.thumb=URL.createObjectURL(frame.blob)
      this.a.bin()
    }
  }
  async seek(time,scrub=false,direction=0,fromStep=false){
    const s=this.s,a=s.asset
    if(!a)return
    this.revealFilm()
    this.pause();this.cancelSeek()
    if(!fromStep){this.stepEpoch++;this.steps=0}
    const cached=this.cached(time,direction)
    if(!cached)this.stopBuffer()
    a.time=clamp(time,0,a.info.duration)
    this.timeFields()
    if(!ready(a)){this.a.sourceRequired();return}
    if(scrub){
      const best=a.strip.reduce((best,v)=>!best||Math.abs(v.time-a.time)<Math.abs(best.time-a.time)?v:best,null)
      if(best&&!s.compare&&Math.abs(best.time-a.time)<Math.max(.3,a.info.duration/14)){
        $('#srcSurface').hidden=false;$('#srcEmpty').hidden=true
        areaFit('src',best.img.width/best.img.height,Number($('#srcZoom').value),...this.pan)
        draw($('#srcCanvas'),best.img)
        $('#srcTag').hidden=false;$('#srcTag').textContent='邻近缩略图'
      }
      this.debounce=setTimeout(()=>{if(a===s.asset)this.seek(a.time)},118)
      return
    }
    const seq=this.seekId=token()
    this.busy=setTimeout(()=>{$$('.busy').forEach(el=>el.hidden=false)},225)
    try{
      const width=clamp(Math.max(Math.round($('#srcStage').clientWidth*devicePixelRatio),1280),640,1920)
      let frame
      if(cached)frame={...cached,img:await createImageBitmap(cached.blob)}
      else {
        const result=await invoke('still',{input:input(a,true),time:a.time,direction,width,lane:'seek',seq})
        if(this.seekId!==seq)return
        frame=await bitmap(result)
      }
      if(this.seekId!==seq){frame.img.close();return}
      if(direction===-1&&Math.abs(time-a.end)<.000002&&frame.time<a.end&&frame.time>=a.start-.000002){
        this.rememberOut(a,a.end,frame.time)
      }
      if(fromStep&&Math.abs(direction)===1&&Math.abs(frame.time-time)>.000002){
        a.variableRate||=Math.abs(Math.abs(frame.time-time)*a.info.fps-1)>.12
      }
      this.setFrame(frame)
    }catch(e){
      if(this.seekId===seq){
        if(this.frame){a.time=this.frame.time;this.timeFields();this.paint()}
        this.a.error(e)
      }
    }finally{
      if(this.seekId===seq){
        clearTimeout(this.busy);this.seekId=0;this.prime()
        $$('.busy').forEach(el=>el.hidden=true)
      }
    }
  }
  async step(dir){
    if(!this.s.asset)return
    if(this.stepping){this.steps=clamp((this.steps||0)+dir,-30,30);return}
    this.stepping=true
    const a=this.s.asset,epoch=this.stepEpoch
    this.steps=dir
    try{
      do{
        const move=this.cached(a.time,this.steps)?this.steps:clamp(this.steps,-5,5)
        this.steps-=move
        await this.seek(a.time,false,move,true)
      }while(epoch===this.stepEpoch&&a===this.s.asset&&this.steps&&!this.s.speed)
    }finally{this.stepping=false;this.steps=0}
  }
  async play(speed=1,restart=false){
    const s=this.s,a=s.asset
    if(!ready(a)){this.a.sourceRequired();return}
    this.revealFilm()
    this.pause();this.cancelSeek();this.stopThumb();this.stopBuffer(true);this.stepEpoch++
    const seq=this.playId=token()
    s.speed=speed;this.playButtons()
    let start=s.loop?a.start:0,end=s.loop?a.end:a.info.duration
    const tick=1/a.info.fps
    if(speed>0){
      if(!restart&&a.time>=start&&a.time<end-tick*.6)start=a.time
    }else if(!restart&&a.time>start+tick*.6&&a.time<=end)end=a.time
    const frames=new Channel()
    let processing=false,latest=null,job=Promise.resolve()
    const drain=async()=>{
      processing=true
      try{
        while(latest&&seq===this.playId){
          const buf=latest;latest=null
          const value=await bitmap(buf)
          if(seq!==this.playId){value.img.close();return}
          this.setFrame(value)
        }
      }catch(e){if(this.playId===seq){this.pause();this.a.error(e)}}finally{processing=false}
    }
    frames.onmessage=buf=>{
      if(this.playId!==seq)return
      latest=buf
      if(!processing)job=drain()
    }
    try{
      const width=Number($('#quality').value)
      await invoke('playback',{input:input(a,true),start,end,width,speed,seq,frames})
      await job
      if(seq!==this.playId)return
      if(s.loop){this.play(speed,true);return}
      this.pause()
      this.paint()
    }catch(e){if(this.playId===seq){this.pause();this.a.error(e)}}
  }
  async thumbnails(positions){
    const a=this.s.asset;if(!ready(a))return
    this.stopThumb()
    const epoch=this.thumbEpoch
    for(const t of positions){
      if(epoch!==this.thumbEpoch||a!==this.s.asset||this.s.speed)return
      if(a.strip.some(x=>Math.abs(x.time-t)<.6/a.info.fps)){this.a.shots();continue}
      try{
        const data=await invoke('still',{input:input(a,true),time:t,width:224,direction:0,lane:'thumb',seq:this.thumbId=token()})
        const p=await bitmap(data)
        if(epoch!==this.thumbEpoch){p.img.close();return}
        p.url=URL.createObjectURL(p.blob)
        a.strip.push(p)
        if(a.strip.length>30){const first=a.strip.shift();URL.revokeObjectURL(first.url);first.img.close()}
        this.a.timeline.request();this.a.shots()
      }catch(e){if(epoch===this.thumbEpoch&&e!=='已取消')this.a.status('缩略图暂不可用 · '+e);return}
    }
  }
  async pin(){
    if(!this.frame||!this.s.asset)return
    const a=this.s.asset,t=this.frame.time,frame=this.frame
    if(this.seekId){this.a.status('请等当前帧定位完成再固定参考');return}
    const report=this.a.stale(a)?null:a.report
    const img=await createImageBitmap(frame.img)
    if(a!==this.s.asset||frame!==this.frame){img.close();return}
    this.s.pin?.img.close()
    this.s.pin={img,report,info:a.info,title:a.title,time:t}
    this.a.changed()
    this.a.status('已固定参考帧 · '+tc(t,a.info.fps)+(report?' · 包含分析记录':a.report?' · 选区或设置已变，仅固定画面':''))
  }
  install(){
    const s=this.s
    const zoom=$('#srcZoom'),stage=$('#srcStage')
    zoom.onchange=()=>{this.pan=[0,0];this.surface()}
    stage.onpointerdown=e=>{
      if(!this.image()||e.button!==0&&e.button!==1)return
      if(s.tool==='crop'&&s.tab.source==='view'&&s.asset&&e.button===0){
        const box=$('#srcSurface').getBoundingClientRect()
        const point=v=>[clamp((v.clientX-box.left)/box.width,0,1),clamp((v.clientY-box.top)/box.height,0,1)]
        const [x,y]=point(e),a=s.asset,prior={...a.area}
        this.pause()
        drag(e,v=>{
          const [u,b]=point(v)
          a.area={x:Math.min(x,u),y:Math.min(y,b),w:Math.abs(u-x),h:Math.abs(b-y)}
          this.surface()
        },()=>{
          const result=a.area
          a.area=prior
          if(result.w<.05||result.h<.05){this.surface();this.a.error('取样框宽和高都需至少为画面的 5%');return}
          this.a.area(result)
        })
        return
      }
      if(s.tool==='picker'&&e.button===0){
        const pixel=this.pixel(e)
        if(pixel)this.a.copy(hex(pixel))
        return
      }
      if(Number(zoom.value)>1){
        const [x,y]=this.pan,ox=e.clientX,oy=e.clientY
        drag(e,v=>{this.pan=[x+v.clientX-ox,y+v.clientY-oy];this.surface()})
      }else if(e.button===0&&!e.target.closest('button'))this.a.focus('source')
    }
    stage.ondblclick=e=>{
      if(e.target.closest('button'))return
      if(!s.asset&&s.tab.source==='view')this.a.open()
      else if(s.tool==='crop'&&s.tab.source==='view')this.a.area({x:0,y:0,w:1,h:1})
      else this.a.maximize('source')
    }
    stage.onpointermove=e=>{
      if(s.tool!=='picker')return
      const p=this.pixel(e)
      if(p){$('#srcRead').textContent=hex(p);this.a.status('当前预览 RGB '+p.join(' / ')+' · 单击复制色值')}
    }
    stage.onpointerleave=()=>{if(s.tool==='picker')this.paint()
    }
    $('#scopeInput').onchange=$('#scopeKind').onchange=()=>{this.scope();this.photo?.request()}
  }
  pixel(e){
    if(!this.image())return
    const cv=$('#srcCanvas'),box=cv.getBoundingClientRect()
    const x=Math.floor((e.clientX-box.left)/box.width*cv.width),y=Math.floor((e.clientY-box.top)/box.height*cv.height)
    if(x>=0&&x<cv.width&&y>=0&&y<cv.height)return Array.from(cv.getContext('2d').getImageData(x,y,1,1).data.slice(0,3))
  }
}
