import {$,esc,nfmt} from './icons.js'
import {grade,tone,scaled,amount,opacity} from './player.js'
import {meter} from './tone.js'
import {choose} from './choose.js'
import {styleMeter,adaptStyle} from './style.js'
import {Wipe} from './wipe.js'
function measure(image,read=meter){
  const {width:w,height:h}=image
  const c=new OffscreenCanvas(w,h).getContext('2d',{willReadFrequently:true})
  c.drawImage(image,0,0)
  return read(c.getImageData(0,0,w,h).data)
}
const recipeId=a=>JSON.stringify([a.grade,a.bypass,a.mix,a.tone,a.blend])
const {invoke}=window.__TAURI__.core
const room=(action,gpu=true)=>invoke('room',{action,gpu})
const tick=()=>new Promise(resolve=>requestAnimationFrame(resolve))
const zero=[0,0,0,0]
const neutral=[0,0]
const nonzero=(p,t)=>p[0]+p[2]>0||t[0]!==0||t[1]!==0
const keyOf=r=>[r.seq,r.width,r.gpu,r.opacity,...r.params,...r.tone].join('/')
async function renderFrame(q){
    const v=await invoke('prove_photo',q)
    const data=v instanceof ArrayBuffer?v:new Uint8Array(v).buffer
    const view=new DataView(data),total=view.getUint32(0,true),render=view.getUint32(4,true)
    const native=view.getUint32(8,true)===0x31524343
    let image,backend
    if(native){
      const w=view.getUint32(16,true),h=view.getUint32(20,true)
      if(w<1||h<1||w>q.width||h>q.width||data.byteLength!==24+4*w*h)throw Error('暗房画幅数据不完整')
      image=await createImageBitmap(new ImageData(new Uint8ClampedArray(data,24),w,h))
      backend=view.getUint32(12,true)?'OpenCL':'CPU'
    }else{
      image=await createImageBitmap(new Blob([data.slice(8)],{type:'image/png'}))
      backend='MCP 兼容 · '+(q.gpu?'自动':'CPU')
    }
    return {image,backend,total,render}
}
export class Photo {
  constructor(state,player,actions){
    this.s=state;this.player=player;this.a=actions
    this.styleLevel=-1
    this.divider=new Wipe($('#wipe'),$('#wipeKnob'),()=>this.player.paint())
    this.offline()
    this.enabled=false;this.generation=0;this.before=false;this.applying=false
    this.dragging=false;this.gpu=$('#photoGPU').value==='auto'
    $('#photoQuality').onchange=()=>this.request()
    $('#photoGPU').onchange=()=>{
      this.gpu=$('#photoGPU').value==='auto'
      this.last='';this.problem='';this.request()
    }
    this.update()
  }
  offline(){
    this.meta={state:'offline'};this.drop()
    this.issue='';this.problem='';this.starting=false
  }
  drop(){
    this.clearWipe();this.shown=null;this.result=null;this.fitting=null
    this.image?.close();this.image=null;this.tag='';this.caption='';this.last=''
    this.eligible=false;this.waiting=null;this.timing='';this.engine=''
  }
  get on(){return this.s.tab.source==='photo'}
  get visible(){return this.on||this.s.tab.source==='scopes'&&$('#scopeInput').value==='photo'}
  get live(){return this.meta.state==='active'}
  get ready(){return !this.fitting&&this.live&&this.eligible&&!this.before&&!this.wiping&&!this.applying&&!this.waiting&&!this.rendering&&!this.problem&&this.on}
  get settled(){
    return this.live&&this.on&&this.image&&this.shown&&this.shown.width>=960&&
      this.last===keyOf(this.shown)&&!this.rendering&&!this.starting&&!this.waiting&&
      !this.before&&!this.dragging&&!this.wiping&&!this.applying&&!this.problem
  }
  fitStatus(){
    const shown=this.result
    if(shown&&(this.meta.seq!==shown.seq||this.s.asset!==shown.asset||this.s.asset.report!==shown.report||
       shown.box.value!==shown.group||shown.box.disabled||recipeId(this.s.asset)!==shown.recipe))this.result=null
    const hint=!this.on||!this.live?'按 F 连接 darktable，在暗房打开照片':
      !this.s.asset?.mix?'先调高色轮下的配方比例':this.before||this.wiping?'请先回到完整配方':!this.settled?'等待当前照片的清晰预览':''
    for(const style of [false,true]){
      const button=$(style?'#fitStyle':'#fitTone'),info=$(style?'#styleInfo':'#fitInfo')
      const reason=style?(this.styleLevel<0?'先选择电影风格档位':hint):
        ($('#balanceSource').disabled?'分析选区后可按照片试配':hint)
      const active=this.fitting?.style===style
      button.disabled=this.fitting?!active:!!reason
      button.textContent=active?'取消试配':style?'按照片调整 · Beta':'按照片试配'
      button.title=active?'停止测量，保留当前配方':reason||(style?'根据照片原有偏色、彩度和明暗调整，结果可撤销':'用暗房预览匹配彩度和明暗跨度，保留色轮设置。可撤销')
      const description=active?(this.fitting.cancel?'正在取消…':'正在测量暗房预览 · '+this.fitting.n):
        this.result?.style===style&&!this.before?this.result.summary:style?'':reason
      if(info.textContent!==description)info.textContent=description
      info.hidden=!description
    }
  }
  async fit(target,unchanged,commit,style=false){
    if(this.fitting){this.fitting.cancel=true;this.update();return}
    const asset=this.s.asset,q=this.shown,index=this.styleLevel
    const box=$(style?'#styleSource':'#balanceSource')
    if(!target||!this.settled||!asset?.mix||box.disabled||(style&&index<0))return
    const job=this.fitting={n:0,cancel:false,style}
    const group=box.value,report=asset.report,signature=recipeId(asset)
    const current=()=>this.fitting===job&&!job.cancel&&this.settled&&this.shown===q&&this.meta.seq===q.seq&&
      this.s.asset===asset&&asset.report===report&&recipeId(asset)===signature&&group===box.value&&!box.disabled&&unchanged()
    this.eligible=false
    this.result=null
    this.update()
    let answer,summary
    try{
      const read=style?styleMeter:meter
      const before=measure(this.image,read)
      const render=async (settings,width)=>{
        if(!current())throw Error('已取消')
        job.n++
        this.fitStatus()
        const copy=await renderFrame({...q,...settings,width})
        try{
          if(!current())throw Error('已取消')
          return measure(copy.image,read)
        }finally{copy.image.close()}
      }
      if(style){
        const base=await render({params:zero,tone:neutral,opacity:100},q.width)
        const probe=(look,width=480)=>{
          const candidate={...asset,...look}
          return render({params:grade(candidate),tone:tone(candidate)},width)
        }
        const best=await adaptStyle(target,index,base,before,probe,t=>probe(t,q.width),asset.mix)
        answer=best.recipe
        summary=answer?'已按照片调整 · Ctrl+Z 回到原档':'未找到更合适的调整，保留原档'
        const row=m=>nfmt(m.chroma,3)+' / '+nfmt(m.span,3)
        const clip=m=>nfmt((m.black+m.bright)*100,2)+'%'
        summary+='\n彩度 / 明暗跨度\n原编辑　'+row(base)+'\n原档　　'+row(before)
        if(answer)summary+='\n调整后　'+row(best.value)
        summary+='\n两端近截断面积　'+clip(before)+(answer?' → '+clip(best.value):'')
      }else{
        const probe=(setting,width=480)=>render({tone:scaled(setting,amount(asset))},width)
        const best=await choose([...asset.tone],before,target,asset.mix,probe,t=>probe(t,q.width))
        const after=best.value
        if(best.method!=='initial')answer=best.tone
        const row=(label,k)=>label+'  '+nfmt(before[k],3)+' → '+nfmt(after[k],3)+'　目标 '+nfmt(target[k],3)
        const diff=k=>Number(((after[k]-before[k])*100).toFixed(2)).toFixed(2)
        summary=[answer?'已试配 · 可撤销':'未找到合适的调整，保留原值',row('彩度','chroma'),row('跨度','span'),
          '近截断面积变化　暗 '+diff('black')+' / 亮 '+diff('bright')+' 个百分点'].join('\n')
      }
    }catch(e){
      if(current())this.a.error(e)
    }finally{
      if(this.fitting===job){
        const valid=current()
        this.fitting=null
        // Probe frames are never proof of the user's final choice. Even a
        // cancelled fit must re-issue the actual recipe to the active editor.
        this.last=''
        this.eligible=false
        if(valid&&answer)commit(answer)
        if(valid&&summary)this.result={summary,style,box,seq:q.seq,asset,report,group,recipe:recipeId(asset)}
        this.request()
      }
    }
  }
  get wiping(){return !!this.divider.axis}
  clearWipe(){
    this.divider.setAxis('')
    this.original?.image.close();this.original=null
  }
  wipe(){
    if(!this.wiping&&!this.ready)return
    if(this.divider.vertical)this.clearWipe()
    else this.divider.next()
    if(this.divider.axis==='x'){
      this.last=''
      this.request()
    }else{
      // Switching axes uses the same verified pair, with no new render.
      this.player.paint();this.update()
    }
  }
  matching(q){
    const b=this.original
    return b&&b.seq===q.seq&&b.width===q.width&&b.gpu===q.gpu
  }
  overlay(canvas){
    const knob=$('#wipeKnob'),image=this.original?.image
    knob.hidden=!(this.on&&this.wiping&&!this.before&&image&&this.shown&&nonzero(this.shown.params,this.shown.tone)&&this.matching(this.shown))
    if(knob.hidden)return false
    const {vertical,position}=this.divider
    const w=vertical?image.width:Math.round(image.width*position)
    const h=vertical?Math.round(image.height*position):image.height
    if(w&&h)canvas.getContext('2d').drawImage(image,0,0,w,h,0,0,w,h)
    return vertical?'上 · 原编辑　／　下 · 临时配方':'左 · 原编辑　│　右 · 临时配方'
  }
  update(){
    const m=this.meta
    const message=this.problem||this.issue||m.message
    const labels={opening:'正在连接 darktable',waiting:'等待暗房照片',offline:'联动 darktable 暗房',error:'无法取得当前照片',active:'正在读取暗房照片',failed:'连接未完成',ended:'暗房已结束'}
    const prompt=!this.enabled?'从这里启动 darktable，在暗房打开照片即可自动同步。如果已独立启动，请先保存并正常关闭。':m.state==='waiting'?'切换到暗房视图，选择要预览的照片。':m.state==='active'?'保留当前版本已有的编辑。':'请在 darktable 中完成启动。'
    $('#photoTitle').textContent=message?'需要检查暗房连接':(labels[m.state]||'darktable')
    $('#photoHint').textContent=message||prompt
    $('#connect').hidden=this.enabled&&!this.problem
    $('#connect').textContent=this.enabled?'重试预览':'启动 darktable 并连接'
    $('#photoName').textContent=m.name||'darktable'
    $('#photoName').title=m.name||''
    $('#indicator').className=message?'issue':this.live?'on':this.enabled?'pending':''
    $('#photoLink').textContent=this.live?'暗房 · '+m.name:this.enabled?labels[m.state]||'darktable':'darktable 联动'
    $('#photoLink').title=message||m.name||'通过 darktable 暗房预览'
    $('#photoTiming').textContent=this.timing
    this.fitStatus()
    $('#before').disabled=!this.live||this.applying||!!this.fitting||!nonzero(grade(this.s.asset),tone(this.s.asset))
    $('#before').classList.toggle('active',!!this.before)
    $('[data-action="sync"]').disabled=!this.enabled||this.applying||this.meta.state==='opening'
    $('[data-action="disconnect"]').disabled=!this.enabled||this.applying
    $('#wipe').disabled=!this.wiping&&!this.ready
    $('#applyPhoto').disabled=!this.ready
    $('#applyPhoto').textContent=this.applying?'正在创建…':'创建暗房版本…'
    $('#applyPhoto').title=this.wiping?'先关闭对比，完整查看当前配方':this.ready?'确认后在 darktable 中创建新版本，保留当前版本':'请先在照片上查看非零配方的清晰预览'
    const b=$('#renderState')
    b.hidden=!this.on||!(this.problem&&this.image||this.starting||this.rendering&&this.live||this.waiting)
    b.textContent=this.problem?this.problem+' · 点击重试':this.starting||this.rendering&&this.gpu&&this.last===''?(this.gpu?'准备 OpenCL · 首次初始化可能需要约一分钟':'正在准备 darktable 引擎'):this.waiting?'正在更新配方…':'正在显影…'
    b.classList.toggle('failed',!!this.problem)
    b.onclick=this.problem?()=>this.retry():null
  }
  async connect(){
    if(this.enabled){this.retry();return}
    this.enabled=true;this.meta={state:'opening'};this.issue='';this.update()
    const gen=++this.generation
    try{
      const m=await room('connect')
      if(gen!==this.generation)return
      this.meta=m;this.update();void this.warm(gen);void this.poll(gen)
    }catch(e){
      if(gen!==this.generation)return
      this.enabled=false;this.offline();this.issue=String(e);this.update();this.a.error(e)
    }
  }
  async warm(gen){
    if(this.warmed||this.starting)return
    this.starting=true;this.update()
    try{
      await room('warm',this.gpu)
      if(gen!==this.generation)return
      this.warmed=true
    }catch(e){
      if(gen===this.generation)this.a.status('暗房引擎初始化未完成 · '+String(e))
    }finally{
      if(gen===this.generation){this.starting=false;this.update();this.request();void this.pump()}
    }
  }
  async poll(gen){
    try{
      const next=await room('status')
      if(gen!==this.generation)return
      if(['failed','ended','offline'].includes(next.state)){
        const msg=next.message||'暗房已断开'
        await this.disconnect()
        this.issue=msg;this.update();this.a.status(msg)
        return
      }
      if(next.seq!==this.meta.seq||next.state!==this.meta.state){
        this.drop()
        this.meta=next;this.before=false;this.problem='';this.issue='';this.dragging=false
        this.player.paint();this.update()
        if(next.state==='active'||next.state==='waiting')void this.warm(gen)
        if(this.live){this.request();this.a.status('暗房已同步 · '+next.name+' · '+next.history+' 条编辑记录')}
      }
    }catch(e){
      if(gen===this.generation){
        this.issue=String(e);this.eligible=false;this.update()
        if(!this.applying){await this.disconnect().catch(()=>{});this.issue=String(e);this.update()}
      }
    }finally{
      if(gen===this.generation&&this.enabled)this.timer=setTimeout(()=>this.poll(gen),this.visible?185:650)
    }
  }
  async disconnect(){
    if(this.applying){this.a.tell('正在等待暗房确认');return}
    this.generation++
    clearTimeout(this.timer)
    const prior=this.enabled
    this.enabled=false;this.warmed=false;this.offline()
    this.player.paint();this.update()
    if(prior)await room('disconnect')
  }
  retry(){
    this.problem='';this.last='';this.request()
  }
  async sync(){
    if(!this.enabled)return
    this.eligible=false;this.update()
    await room('sync')
  }
  toggle(){
    if(!this.live)return
    this.clearWipe();this.before=!this.before
    this.player.paint()
    this.request()
  }
  request(){
    if(!this.visible||!this.live||this.applying){
      if(this.fitting)this.fitting.cancel=true
      this.waiting=null;this.update();return}
    if(this.fitting){this.fitting.cancel=true;this.update();return}
    const params=grade(this.s.asset),extra=tone(this.s.asset)
    if(!nonzero(params,extra)){
      this.before=false
      if(this.wiping){this.clearWipe();this.player.paint()}
    }
    const q={seq:this.meta.seq,params:this.before?zero:params,tone:this.before?neutral:extra,opacity:this.before?100:opacity(this.s.asset),width:this.dragging&&!this.before?480:Number($('#photoQuality').value),gpu:this.gpu}
    const key=keyOf(q)
    if(!this.rendering&&this.last===key&&this.image&&!this.problem){
      this.waiting=null
      this.eligible=nonzero(q.params,q.tone)&&q.width>=960
      this.update();return
    }
    const same=job=>job?.key===key&&job.gen===this.generation&&job.asset===this.s.asset
    if(same(this.waiting)||same(this.rendering)&&!this.waiting){this.update();return}
    this.waiting={q,key,asset:this.s.asset,gen:this.generation,at:performance.now()}
    this.eligible=false;this.problem='';this.update()
    if(!this.starting&&!this.rendering)void this.pump()
  }
  async pump(){
    if(this.rendering||!this.waiting||!this.live||this.starting||!this.visible)return
    const job=this.rendering=this.waiting
    this.waiting=null
    this.update()
    const {key,q,asset,gen,at}=job
    const active=()=>gen===this.generation&&this.meta.seq===q.seq&&this.s.asset===asset&&this.visible
    const obsolete=()=>!active()||this.waiting&&(!this.dragging||this.waiting.q.width!==480||q.width!==480)
    try{
      // A baseline read clears the native proof. Always complete the pair
      // with a fresh, verified recipe before allowing version creation.
      const needBase=this.wiping&&q.width>=960&&nonzero(q.params,q.tone)&&!this.matching(q)
      if(needBase){
        const base=await renderFrame({...q,params:zero,tone:neutral,opacity:100})
        if(obsolete()){base.image.close();return}
        if(this.wiping){
          this.original?.image.close()
          this.original={seq:q.seq,width:q.width,gpu:q.gpu,image:base.image}
        }else base.image.close()
      }
      const {image,backend,total,render}=await renderFrame(q)
      if(obsolete()){image.close();return}
      if(this.wiping&&this.matching(q)&&(image.width!==this.original.image.width||image.height!==this.original.image.height)){
        this.clearWipe()
        this.a.tell('原编辑和配方画幅不同，已关闭对比')
      }
      this.shown=q
      this.image?.close();this.image=image
      this.tag=q.width<960?'拖动预览':nonzero(q.params,q.tone)?'darktable · 临时配方':'darktable · 原编辑'
      const m=this.meta
      this.caption=m.history+' 条编辑 · '+(m.replace?'替换上次 CCRE':m.rgb?'保留已有色彩平衡':'当前版本')+' · '+image.width+'×'+image.height
      this.engine='darktable 5.8 · '+backend
      this.last=key;this.problem=''
      this.player.paint()
      // While dragging, submit the next pending 480 px update after the
      // first paint opportunity. Keep a full extra frame for settled images.
      await tick()
      if(q.width>=960||!this.waiting)await tick()
      if(!active())return
      const elapsed=Math.round(performance.now()-at)
      this.timing=elapsed+' ms'
      $('#photoTiming').title=(q.width<960?'拖动预览送入画布后计时 ':'从最后一次参数变化到绘制后下一帧 ')+elapsed+' ms · 本机处理 '+total+' ms · '+backend+' 显影往返 '+render+' ms'
      this.eligible=nonzero(q.params,q.tone)&&q.width>=960&&!this.waiting&&this.last===key
    }catch(e){
      if(!active()||this.waiting)return
      if(this.gpu&&q.gpu&&!String(e).includes('变化')){
        this.gpu=false;$('#photoGPU').value='cpu';this.last=''
        this.a.status('照片自动加速不可用，切换 CPU · '+String(e))
        this.request()
      }else{
        this.problem=String(e);this.eligible=false;this.a.error(e)
      }
    }finally{
      this.rendering=null;this.update()
      if(this.waiting&&!this.starting)void this.pump()
    }
  }
  async apply(){
    if(!this.ready)return
    const {name,seq,replace}=this.meta,params=grade(this.s.asset),extra=tone(this.s.asset),alpha=opacity(this.s.asset),key=this.last
    const answer=await this.a.dialog('创建新的暗房版本',`<p>${esc(name)}</p>
      <p>将在新版本中${replace?'替换已有的':'添加'} CCRE 色彩平衡。保留当前版本，照片原文件不变。</p><p>创建版本时，darktable 会将当前尚未保存的编辑同步到图库，并可能按你的设置更新 XMP。</p>
      <p class="hint">阴影 ${nfmt(params[0],4)} / ${nfmt(params[1],1)}°　高光 ${nfmt(params[2],4)} / ${nfmt(params[3],1)}°<br>全局彩度 ${nfmt(extra[0]*100,1)}%　对比度 ${nfmt(extra[1]*100,1)}%　混合 ${alpha}%</p>`,'创建版本','取消')
    if(!answer)return
    if(!this.ready||seq!==this.meta.seq||key!==this.last){this.a.tell('照片或配方已更新，请重新确认');return}
    this.applying=true;this.update()
    try{
      const response=await invoke('create_version',{seq,params,tone:extra,opacity:alpha})
      this.a.tell('已创建暗房版本 '+response.version+' · 保留当前版本')
    }finally{this.applying=false;this.eligible=false;this.last='';this.update()}
  }
}
