import {$,clamp,tc,drag,color} from './icons.js'
import {fitCanvas} from './graphics.js'
export function cutTimes(a){
  const r=a.report
  const base=r?r.cuts.map(i=>r.frames[i].time):[]
  const q=a.nearby
  if(!q||q.bars!==a.settings.bars)return base
  const first=q.shots[0],last=q.shots.at(-1)
  const outside=first?base.filter(t=>t<first.start||t>last.end):base
  return Array.from(new Set([...outside,...q.cuts]))
}
const blue='#52a8ff', gray='#aaa'
function rect(c,x,y,w,h,ink){c.fillStyle=ink;c.fillRect(x,y,w,h)}
function text(c,s,x,y,ink=gray,size=11,mono=false){
  c.fillStyle=ink;c.font=`${size}px ${mono?'Consolas':'"Segoe UI","Microsoft YaHei UI"'}`;c.fillText(s,x,y)
}
function path(c,points,ink){
  c.beginPath();c.moveTo(...points[0])
  for(const pt of points.slice(1))c.lineTo(...pt)
  c.fillStyle=ink;c.fill()
}
function playhead(c,x,y,h){
  x=Math.round(x)+.5
  rect(c,x-.6,y,1.2,h,blue)
  path(c,[[x-6,y],[x+6,y],[x+6,y+8],[x,y+14],[x-6,y+8]],blue)
}
function marker(c,x,y){
  path(c,[[x-4,y],[x+4,y],[x+4,y+7],[x,y+11],[x-4,y+7]],'#67bc74')
}
function ticks(c,left,width,from,to,top,h,fps,small=false){
  const span=to-from
  const choices=[1/fps,2/fps,5/fps,10/fps,.5,1,2,5,10,15,30,60,120,300,600,900,1800,3600,7200,14400,28800,86400,172800,604800]
  const major=choices.find(v=>width*v/span>(small?56:92))||choices.at(-1)
  const minor=major*fps<3?major:major<1?(Math.max(1,Math.round(major*fps/5))/fps):major/5
  const x=t=>left+(t-from)/span*width
  for(let t=Math.ceil((from-1e-9)/minor)*minor;t<=to+.0001;t+=minor){
    rect(c,Math.round(x(t)),top+h-4,1,4,'#737373')
  }
  for(let j=Math.ceil(from/major-1e-8);j*major<=to+1e-7;j++){
    const t=j*major,xx=Math.round(x(t))
    rect(c,xx,top+h-(small?8:10),1,small?8:10,'#a4a4a4')
    if(!small&&xx<left+width-68)text(c,tc(t,fps),xx+3,top+13,'#b7b7b7',11,true)
  }
}
function thumb(c,image,x,y,w,h){
  const s=Math.max(w/image.width,h/image.height),sw=w/s,sh=h/s
  c.drawImage(image,(image.width-sw)/2,(image.height-sh)/2,sw,sh,x,y,w,h)
}
function density(c,frames,x,view,w,y,h,continuous){
  if(!frames?.length)return
  const shown=frames.filter(f=>f.time>=view[0]&&f.time<=view[1])
  if(!shown.length)return
  const samples=[]
  let prev=-1e8
  for(const f of shown){
    const u=x(f.time)
    if(u-prev<1)continue
    samples.push(f);prev=u
  }
  for(let i=0;i<samples.length;i++){
    const f=samples[i],u=x(f.time),next=samples[i+1]
    const width=continuous&&next&&f.range===next.range?Math.min(x(next.time)-u+1,Math.max(10,w*.12)):3
    rect(c,u,y,width,Math.max(6,h*.26),color(f.swatch))
    const t=y+h*.32,hh=h*.64
    rect(c,u,t+(1-f.p95)*hh,width,Math.max(1,(f.p95-f.p05)*hh),'#27554e')
    rect(c,u,t+(1-f.median)*hh,width,1.4,'#6fc8aa')
    rect(c,u,t+(1-Math.min(1,f.chroma*6))*hh,width,1,'#d0ad64')
  }
}
const clipColors=['#6494bc','#9076ba','#508f89','#b4835c','#ad738d']
function lanes(clips){
  const ends=[]
  return [...clips].sort((a,b)=>a.start-b.start).map(clip=>{
    let lane=ends.findIndex(v=>v<=clip.start+1e-6)
    if(lane<0)lane=ends.length
    ends[lane]=clip.end
    return [clip,lane]
  })
}
export class Timeline{
  constructor(state,actions){
    this.s=state;this.a=actions;this.boxes=[];this.dragging=false;this.queued=false
    this.canvas=$('#tracks')
    this.canvas.onpointerdown=e=>this.pointer(e,false)
    this.canvas.onpointermove=e=>this.hover(e)
    this.canvas.ondblclick=e=>{
      if(e.button||!this.s.asset||!this.g||e.offsetX<this.g.left)return
      const b=this.hit(e)
      if(b)this.a.rename(b.clip)
      else if(e.offsetY<this.g.rule)this.a.marker()
    }
    this.canvas.onwheel=e=>{
      if(!this.s.asset||!this.g)return
      e.preventDefault()
      if(e.shiftKey||Math.abs(e.deltaX)>Math.abs(e.deltaY))this.pan((e.deltaX||e.deltaY)/this.g.width)
      else this.zoom(e.deltaY<0?1.28:1/1.28,this.timeAt(e,false))
    }
    {
      const el=$('#srcRuler')
      el.onpointerdown=e=>this.pointer(e,true)
      el.onpointermove=e=>{
        if(!this.s.asset)return
        const {start,end,info}=this.s.asset
        const t=this.timeAt(e,true), eps=info.duration*7/el.clientWidth
        el.style.cursor=Math.min(Math.abs(start-t),Math.abs(end-t))<eps?'ew-resize':'default'
      }
    }
    $('#timeBar').onpointerdown=e=>this.scroll(e)
  }
  request(){
    if(this.queued)return
    this.queued=true
    requestAnimationFrame(()=>{this.queued=false;this.paint()})
  }
  set(from,to){
    const a=this.s.asset;if(!a)return
    const dur=a.info.duration
    const len=clamp(to-from,Math.min(dur,4/a.info.fps),dur)
    const left=clamp(from,0,dur-len)
    a.view=[left,left+len];this.request()
    clearTimeout(this.fillTimer)
    if(!this.s.speed&&!this.s.task)this.fillTimer=setTimeout(()=>{if(this.s.asset===a&&!this.s.speed&&!this.s.task)this.a.fill()},450)
  }
  pan(fraction){const [l,r]=this.s.asset.view;const d=(r-l)*fraction;this.set(l+d,r+d)}
  zoom(factor,anchor){
    const a=this.s.asset;if(!a)return
    const [l,r]=a.view,t=anchor??(a.time<l||a.time>r?(l+r)/2:a.time)
    this.set(t-(t-l)/factor,t+(r-t)/factor)
  }
  follow(){
    const a=this.s.asset;if(!a||this.dragging)return
    const [l,r]=a.view
    if(a.time>r||a.time<l)this.set(a.time-.14*(r-l),a.time+.86*(r-l))
  }
  scroll(e){
    const a=this.s.asset;if(!a||e.button)return
    const bar=$('#timeBar').getBoundingClientRect(),delta=a.info.duration/bar.width
    const pos=e.clientX-bar.left, [l,r]=a.view,origin=e.clientX
    const part=e.target=== $('#handle').firstElementChild?-1:e.target===$('#handle').lastElementChild?1:0
    if(e.target===$('#timeBar')){this.set(pos*delta-(r-l)/2,pos*delta+(r-l)/2);return}
    drag(e,v=>{
      const d=(v.clientX-origin)*delta
      if(part===-1)this.set(clamp(l+d,0,r-4/a.info.fps),r)
      else if(part===1)this.set(l,clamp(r+d,l+4/a.info.fps,a.info.duration))
      else this.set(l+d,r+d)
    })
  }
  timeAt(e,mini){
    const a=this.s.asset;if(!a)return 0
    const box=(mini?e.currentTarget:this.canvas).getBoundingClientRect()
    const g=this.g
    const t=mini?(e.clientX-box.left)/box.width*a.info.duration:g.from+(e.clientX-box.left-g.left)/g.width*(g.to-g.from)
    return clamp(t,0,a.info.duration)
  }
  hit(e){return this.boxes.find(b=>e.offsetX>=b.x&&e.offsetX<=b.x+b.w&&e.offsetY>=b.y&&e.offsetY<b.y+b.h)}
  hover(e){
    const a=this.s.asset
    if(!a||this.dragging||!this.g)return
    if(e.offsetX<this.g.left){
      this.canvas.title='';this.canvas.style.cursor='default';return
    }
    const b=this.hit(e)
    const edge=e.offsetY<this.g.rule&&Math.min(Math.abs(e.offsetX-this.g.x(a.start)),Math.abs(e.offsetX-this.g.x(a.end)))<=6
    this.canvas.title=tc(this.timeAt(e,false),a.info.fps)+' · '+(b?b.clip.title:edge?'拖动调整分析范围':'Shift 拖动选择分析范围')
    this.canvas.style.cursor=e.shiftKey?'crosshair':edge?'ew-resize':b?'pointer':'default'
  }
  pointer(e,mini){
    const a=this.s.asset;if(!a||e.button!==0&&e.button!==1||!this.g)return
    if(mini&&e.currentTarget.id==='srcRuler'&&this.s.compare)return
    const fps=a.info.fps,dur=a.info.duration,tick=1/fps
    const box=e.currentTarget.getBoundingClientRect(),g=this.g
    const left=mini?0:g.left,width=mini?box.width:g.width,from=mini?0:g.from,to=mini?dur:g.to
    if(e.offsetX<left)return
    const unit=(to-from)/width
    const get=evt=>clamp(from+(evt.clientX-box.left-left)*unit,0,dur)
    const origin=get(e),ox=e.clientX,init=[a.start,a.end]
    if(e.button===1){
      const [l,r]=a.view
      drag(e,v=>{const dx=unit*(ox-v.clientX);this.set(l+dx,r+dx)})
      return
    }
    const hit=mini?null:this.hit(e)
    if(hit&&!e.shiftKey){this.a.choose(hit.clip,e.ctrlKey);return}
    let handle=null
    if(e.shiftKey)handle='both'
    else if(mini||e.offsetY<g.rule){
      const d0=Math.abs(origin-a.start),d1=Math.abs(origin-a.end)
      if(Math.min(d0,d1)<=unit*6)handle=d0<=d1?'in':'out'
    }
    const mark=a.marks.find(z=>Math.abs(z.time-origin)<unit*5)
    if(!handle&&mark&&e.offsetY<12){this.a.go(mark.time);return}
    this.a.pause()
    this.dragging=true
    const change=(v,end)=>{
      const t=get(v)
      if(handle){
        let [l,r]=init
        if(handle==='both'){l=clamp(Math.min(origin,t),0,Math.max(0,dur-tick));r=clamp(Math.max(origin,t),Math.min(l+tick,dur),dur)}
        else if(handle==='in')l=clamp(t,0,Math.max(0,r-tick))
        else r=clamp(t,Math.min(l+tick,dur),dur)
        this.a.range(l,r,end,init)
        const useRight=handle==='out'||handle==='both'&&t>=origin
        if(useRight&&end)this.a.go(r,false,-1)
        else this.a.go(useRight?Math.max(l,r-tick):l,!end)
      }else this.a.go(t,!end)
    }
    change(e,false)
    drag(e,v=>change(v,false),v=>{this.dragging=false;change(v,true)})
  }
  mini(key){
    const props=fitCanvas($('#'+key+'Ruler'));if(!props)return
    const [c,w,h]=props, a=this.s.asset
    rect(c,0,h-1,w,1,'#555')
    if(!a)return
    const pinned=key==='src'&&this.s.compare?this.s.pin:null
    const {duration,fps}=pinned?.info||a.info
    const x=t=>t/duration*(w-1)
    if(!pinned){
      rect(c,x(a.start),3,x(a.end)-x(a.start),h-3,'#454545')
      rect(c,x(a.start),3,2,h-3,'#c4c4c4');rect(c,x(a.end)-2,3,2,h-3,'#c4c4c4')
      for(const m of a.marks)marker(c,x(m.time),0)
    }
    ticks(c,0,w,0,duration,0,h,fps,true)
    playhead(c,x(pinned?.time??a.time),0,h)
  }
  paint(){
    this.mini('src')
    const props=fitCanvas(this.canvas);if(!props)return
    const [c,w,h]=props,a=this.s.asset
    const left=56,width=w-left-5
    if(width<1)return
    const [from,to]=a?.view||[0,60]
    const x=t=>left+(t-from)/(to-from)*width
    const rule=h>150?33:25
    this.g={from,to,left,width,x,rule}
    this.boxes=[]
    const tracks=lanes(a?.clips||[])
    const nLanes=tracks.some(([_,i])=>i>0)&&h>200?2:1
    const available=h-rule-4
    const clipH=tracks.length?clamp(Math.floor(available*.23),21,49):0
    const videoH=Math.max(25,Math.round((available-clipH)*(h>150?.52:.55)))
    const videoY=rule+clipH+1,chartY=videoY+videoH+2
    const chartH=Math.max(10,h-chartY-2)
    rect(c,0,0,w,h,'#191919')
    for(const [y,hh,title] of [[rule,clipH,'选段'],[videoY,videoH,'画面'],[chartY,chartH,'色彩']]){
      if(!hh)continue
      rect(c,left,y,width,hh,'#222')
      text(c,title,12,Math.round(y+hh/2)+4,'#c6c6c6',11)
    }
    text(c,'时间码',12,rule-10,'#969696',10)
    c.save();c.beginPath();c.rect(left,0,width,h);c.clip()
    rect(c,left,0,width,rule-1,'#1d1d1d')
    if(a){
      rect(c,x(a.start),0,x(a.end)-x(a.start),rule-1,'#414141')
      rect(c,x(a.start),0,x(a.end)-x(a.start),2,'#b8b8b8')
    }
    ticks(c,left,width,from,to,0,rule-1,a?.info.fps||24)
    if(a){
      const thumbs=a.strip||[],vh=videoH-2
      const count=Math.max(1,Math.round(width/Math.max(34,vh*a.info.width/a.info.height)))
      const tw=width/count
      for(let j=0;thumbs.length&&j<count;j++){
        const t=from+(j+.5)/count*(to-from)
        const best=thumbs.reduce((p,v)=>Math.abs(v.time-t)<Math.abs(p.time-t)?v:p)
        if(Math.abs(best.time-t)<=Math.max((to-from)*tw/width,(to-from)/14)){
          thumb(c,best.img,left+j*tw+1,videoY+1,tw-1,vh)
        }
      }
      if(a.report)density(c,a.report.frames,x,[from,to],width,chartY+1,chartH-2,a.report.request.mode==="dense")
      else text(c,'分析后显示色彩与明度',left+10,chartY+chartH/2+4,'#888',11)
      for(const time of cutTimes(a)){
        if(time<from||time>to)continue
        const v=x(time)
        rect(c,v,videoY,1,videoH,'#0f1d26');path(c,[[v-3,videoY],[v+3,videoY],[v,videoY+5]],'#f0b552')
      }
      for(const [clip,lane] of tracks){
        const cy=rule+1+lane%nLanes*clipH/nLanes,ch=clipH/nLanes-2
        const l=x(clip.start),r=x(clip.end),cw=Math.max(2,r-l-1),active=a.chosen.includes(clip.id)
        if(r<left||l>w)continue
        this.boxes.unshift({x:l,y:cy,w:cw,h:ch,clip})
        rect(c,l,cy,cw,ch,clipColors[(clip.tint??1)%clipColors.length])
        if(active){c.strokeStyle='#e8e8e8';c.lineWidth=1.5;c.strokeRect(l+.75,cy+.75,cw-1.5,ch-1.5)}
        if(cw>22){
          c.save();c.beginPath();c.rect(l+3,cy,cw-7,ch);c.clip()
          text(c,clip.title,Math.max(l,left)+5,cy+Math.min(ch/2+4,16),'#11141b',11);c.restore()
        }
      }
      if(a.start>from)rect(c,left,rule,x(a.start)-left,h-rule,'#0004')
      if(a.end<to)rect(c,x(a.end),rule,w-x(a.end),h-rule,'#0004')
      for(const [t,sign] of [[a.start,1],[a.end,-1]]){
        const z=x(t)-(sign===-1?2:0)
        rect(c,z,0,2,rule-1,'#e0e0e0')
        rect(c,z,0,sign*7,3,'#e0e0e0')
      }
      for(const m of a.marks)marker(c,x(m.time),0)
      playhead(c,x(a.time),0,h)
    }
    c.restore()
    const slider=$('#handle'), ratio=a?(to-from)/a.info.duration:1
    slider.style.width=100*ratio+'%'
    slider.style.left=`min(${a?100*from/a.info.duration:0}%,calc(100% - 18px))`
  }
}
