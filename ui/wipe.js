// Shared by the darkroom monitor and the portable gallery. Position is always
// the fraction occupied by the original, measured from the left or the top.
export class Wipe {
  constructor(button,knob,draw,original='原编辑'){
    this.button=button
    this.knob=knob
    this.original=original
    this.draw=draw
    this.setAxis('')
    knob.onkeydown=e=>{
      const [less,more]=this.vertical?['ArrowUp','ArrowDown']:['ArrowLeft','ArrowRight']
      if(![less,more,'Home','End'].includes(e.key))return
      e.stopPropagation();e.preventDefault()
      this.move(e.key==='Home'?0:e.key==='End'?1:this.position+(e.key===less?-1:1)*(e.shiftKey?.1:.01))
    }
    knob.ondblclick=e=>{e.stopPropagation();this.move(.5)}
    knob.onpointerdown=e=>{
      if(e.button!==0||!e.isPrimary||!this.axis)return
      e.stopPropagation();e.preventDefault()
      knob.focus({preventScroll:true})
      knob.setPointerCapture(e.pointerId)
      this.pointer=e.pointerId
    }
    knob.onpointermove=e=>{
      if(e.pointerId!==this.pointer||!knob.hasPointerCapture(e.pointerId))return
      const box=knob.parentElement.getBoundingClientRect()
      this.move(this.vertical?(e.clientY-box.top)/box.height:(e.clientX-box.left)/box.width)
    }
    knob.onlostpointercapture=()=>{this.pointer=null}
  }
  get vertical(){return this.axis==='y'}
  next(){this.setAxis(this.axis===''?'x':this.axis==='x'?'y':'')}
  setAxis(axis){
    const {button,knob}=this
    if(this.pointer!=null&&knob.hasPointerCapture(this.pointer))knob.releasePointerCapture(this.pointer)
    this.pointer=null
    this.axis=axis
    this.position=.5
    button.textContent=!axis?'拉帘对比':this.vertical?'上下对比':'左右对比'
    button.title=!axis?'左右拖动对比，再点改为上下，第三次关闭':this.vertical?
      '上方是'+this.original+'，下方是修改版。点击关闭对比':'左侧是'+this.original+'，右侧是修改版。点击切换到上下对比'
    button.classList.toggle('active',!!axis)
    button.setAttribute('aria-pressed',!!axis)
    if(!axis)knob.hidden=true
    knob.setAttribute('aria-orientation',this.vertical?'vertical':'horizontal')
    knob.setAttribute('aria-label',this.original+'所占'+(this.vertical?'高度':'宽度'))
    knob.title='拖动或按'+(this.vertical?'上下':'左右')+'键调整分界，双击居中'
    this.place()
  }
  place(){
    this.knob.style.setProperty('--split',this.position*100+'%')
    this.knob.setAttribute('aria-valuenow',Math.round(this.position*100))
  }
  move(value){
    if(!this.axis||this.knob.hidden||!Number.isFinite(value))return
    this.position=Math.min(1,Math.max(0,value))
    this.place()
    this.draw()
  }
}
