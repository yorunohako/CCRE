import {$,clamp,color} from './icons.js'
export function fitCanvas(canvas,w,h){
  const d=Math.min(2.5,window.devicePixelRatio||1)
  if(w==null)w=canvas.clientWidth
  if(h==null)h=canvas.clientHeight
  if(w<1||h<1)return
  if(canvas.width!==Math.round(w*d))canvas.width=Math.round(w*d)
  if(canvas.height!==Math.round(h*d))canvas.height=Math.round(h*d)
  const c=canvas.getContext('2d')
  c.setTransform(d,0,0,d,0,0)
  c.clearRect(0,0,w,h)
  return [c,w,h]
}
export function areaFit(key,ratio,scale=1,dx=0,dy=0){
  const box=$('#'+key+'Stage'), view=$('#'+key+'Surface')
  const w=box.clientWidth,h=box.clientHeight
  if(!w||!h)return
  const x=Math.min(w,h*ratio),y=x/ratio
  view.style.width=x+'px';view.style.height=y+'px'
  view.style.transform=`translate(${clamp(dx,Math.min(0,(w-x*scale)/2),Math.max(0,(x*scale-w)/2))}px,${clamp(dy,Math.min(0,(h-y*scale)/2),Math.max(0,(y*scale-h)/2))}px) scale(${scale})`
}
export function draw(canvas,image){
  if(!image)return
  if(canvas.width!==image.width||canvas.height!==image.height){canvas.width=image.width;canvas.height=image.height}
  canvas.getContext('2d',{alpha:false}).drawImage(image,0,0)
}
export function wheelDraw(el){
  const size=260
  const ctx=el.getContext('2d')
  el.width=size;el.height=size
  const m=size/2
  const gradient=ctx.createConicGradient(0,m,m)
  for(const [deg,ink] of [[0,'#ff6440'],[30,'#ffad45'],[60,'#fde966'],[90,'#a8e841'],[120,'#51da6a'],[150,'#40db9a'],[180,'#4ae0e4'],[210,'#46a2fa'],[240,'#636ffd'],[270,'#b766ed'],[300,'#f14dc6'],[330,'#ff4982'],[360,'#ff6440']]){
    gradient.addColorStop(1-deg/360,ink)
  }
  ctx.fillStyle=gradient;ctx.fillRect(0,0,size,size)
  const shadow=ctx.createRadialGradient(m,m,0,m,m,m)
  shadow.addColorStop(0,'#444444');shadow.addColorStop(.51,'#353535cc');shadow.addColorStop(.90,'#2828288a');shadow.addColorStop(.91,'#00000020');shadow.addColorStop(1,'#00000000')
  ctx.fillStyle=shadow;ctx.fillRect(0,0,size,size)
  ctx.strokeStyle='#ffffff37';ctx.lineWidth=1
  ctx.beginPath();ctx.moveTo(m,9);ctx.lineTo(m,size-9);ctx.moveTo(9,m);ctx.lineTo(size-9,m);ctx.stroke()
  ctx.beginPath();ctx.arc(m,m,m*.9,0,Math.PI*2);ctx.strokeStyle='#151515ba';ctx.lineWidth=2;ctx.stroke()
}
const source=document.createElement('canvas')
const sc=source.getContext('2d',{willReadFrequently:true})
const rgbInk=['#eb6065','#61c67c','#5f9cff']
function line(c,x,y,x2,y2,stroke,width=1){
  c.beginPath();c.moveTo(x,y);c.lineTo(x2,y2);c.strokeStyle=stroke;c.lineWidth=width;c.stroke()
}
function density(c,x,y,w,h,bins,rgb,alpha=1){
  const temp=document.createElement('canvas')
  temp.width=w;temp.height=h
  const ctx=temp.getContext('2d'),img=ctx.createImageData(w,h)
  for(let i=0;i<w*h;i++){
    if(!bins[i])continue
    const p=i*4
    img.data[p]=rgb[0];img.data[p+1]=rgb[1];img.data[p+2]=rgb[2];img.data[p+3]=255*(1-Math.exp(-alpha*bins[i]))
  }
  ctx.putImageData(img,0,0);c.drawImage(temp,x,y)
}
export function scopes(canvas,input,kind){
  const props=fitCanvas(canvas)
  if(!props||!input?.width)return
  const [c,W,H]=props
  if(W<100||H<60)return
  source.width=480;source.height=Math.max(48,Math.round(480*input.height/input.width))
  sc.drawImage(input,0,0,source.width,source.height)
  const pixels=sc.getImageData(0,0,source.width,source.height).data
  const dual=kind==='all'
  c.font='10px Consolas';c.fillStyle='#ababab'
  const left=29,top=22,w=Math.max(1,Math.floor((dual?W*.54:W)-left-12)),h=Math.max(1,Math.floor(H-top-23))
  if(kind!=='vector'){
    c.fillText(({rgb:'RGB 分量',hist:'RGB 直方图'})[kind]||'波形 · Y′  (%)',7,13)
    c.fillStyle='#171818';c.fillRect(left,top,w,h)
    for(let i=0;i<=10;i++){
      const y=top+i*h/10
      c.fillStyle='#9e9e9e'
      if(i%2===0&&kind!=='hist')c.fillText(String(100-i*10),5,y+3)
      line(c,left,y,left+w,y,'#444',i%5===0?1:.5)
    }
    if(kind==='hist'){
      for(let k=0;k<3;k++){
        const hist=new Float32Array(256)
        for(let i=k;i<pixels.length;i+=4)hist[pixels[i]]++
        const scale=h/Math.sqrt(Math.max(...hist))
        c.beginPath();c.moveTo(left,top+h)
        for(let j=0;j<256;j++)c.lineTo(left+j*w/255,top+h-Math.sqrt(hist[j])*scale)
        c.lineTo(left+w,top+h);c.closePath();c.fillStyle=rgbInk[k]+'55';c.fill();c.strokeStyle=rgbInk[k];c.stroke()
      }
    }else{
      const n=kind==='rgb'?3:1
      for(let k=0;k<n;k++){
        const bins=new Uint32Array(w*h)
        for(let i=0;i<pixels.length;i+=4){
          const value=n===1?.2126*pixels[i]+.7152*pixels[i+1]+.0722*pixels[i+2]:pixels[i+k]
          const x=(((i/4%source.width)/source.width+k)*w/n)|0
          bins[Math.round((1-value/255)*(h-1))*w+x]++
        }
        density(c,left,top,w,h,bins,n===1?[201,234,228]:[[244,88,88],[83,239,117],[76,153,255]][k],.45)
      }
    }
    c.fillStyle='#a8a8a8';c.fillText(kind==='hist'?'0                       255':'显示信号 · sRGB',left,H-6)
  }
  if(dual||kind==='vector'){
    const offset=dual?Math.floor(W*.54):0
    const x=Math.round((offset+W)/2),y=Math.round(H/2),r=Math.max(20,Math.floor(Math.min(W-offset,H)*.4))
    c.fillStyle='#aaa';c.fillText('矢量 · Cb Cr',offset+8,13)
    for(const f of [.25,.5,.75,1]){
      c.beginPath();c.arc(x,y,f*r,0,2*Math.PI);c.strokeStyle=f===1?'#777':'#383838';c.stroke()
    }
    for(let j=0;j<6;j++){
      const a=Math.PI*j/3
      line(c,x,y,x+Math.cos(a)*r,y+Math.sin(a)*r,'#454545',.6)
    }
    const pos=(r1,g,b)=>{
      const l=.2126*r1+.7152*g+.0722*b
      return [(b-l)/.9278, (l-r1)/.7874]
    }
    const bins=new Uint32Array((r*2+1)**2)
    for(let i=0;i<pixels.length;i+=4){
      const [u,v]=pos(pixels[i]/255,pixels[i+1]/255,pixels[i+2]/255)
      const a=Math.round(r*(1+u)),b=Math.round(r*(1+v))
      if(a>=0&&a<=2*r&&b>=0&&b<=2*r)bins[b*(2*r+1)+a]++
    }
    density(c,x-r,y-r,r*2+1,r*2+1,bins,[172,243,231],.38)
    for(const [name,rr,g,b] of [['R',1,0,0],['M',1,0,1],['B',0,0,1],['C',0,1,1],['G',0,1,0],['Y',1,1,0]]){
      const [u,v]=pos(rr,g,b),m=.75*r
      c.strokeStyle=c.fillStyle=color([rr,g,b].map(k=>k?224:92))
      c.strokeRect(x+m*u-3,y+m*v-3,6,6)
      c.fillText(name,x+m*u-3,y+m*v-6)
    }
  }
}
