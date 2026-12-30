import {meter} from './tone.js'

const clamp=(v,lo,hi)=>Math.max(lo,Math.min(hi,v))
const dot=(a,b)=>a.reduce((s,x,i)=>s+x*b[i],0)
const sub=(a,b)=>a.map((x,i)=>x-b[i])

// Same OKLab bins and low-pigment kernel as the movie measurement. Use a
// continuous amount of support, including on photos with no near-neutrals.
export function styleMeter(bytes,channels=4){
  const bins=Array.from({length:7},()=>[0,0,0])
  const n=bytes.length/channels
  const stats=meter(bytes,channels,(y,a,b,c)=>{
    const bin=bins[Math.floor(y*10)-2]
    if(!bin)return
    const r=c/(Math.max(y,.30)*.064),w=1/(1+r*r*r*r)
    bin[0]+=w;bin[1]+=w*a;bin[2]+=w*b
  })
  stats.bands=bins.map(([w,a,b])=>[a/Math.max(1,w),b/Math.max(1,w)])
  stats.weights=bins.map(([w])=>Math.min(1,w/(.015*n)))
  return stats
}

// A photo already close to the movie's hue needs less of that displacement.
// Preserve part of the scene light even at high intensity. Keep bins fixed to
// the original edit's support so a candidate cannot win by losing a color.
function objective(style,index,base,mix){
  const level=style.levels[index],fraction=[.24,.5,.78][index]*mix/100
  const weights=base.weights.map((w,i)=>w*style.weights[i])
  const sum=Math.max(1,weights.reduce((a,b)=>a+b))
  const target=base.bands.map((pair,i)=>pair.map((x,j)=>{
    const d=level.bands[i][j],size=Math.hypot(...level.bands[i])
    const correction=fraction*size/(size+.004)
    return x*(1-correction)+mix/100*d
  }))
  const goalC=base.chroma+fraction*(style.chroma-base.chroma)
  const goalSpan=base.span+fraction*(style.span-base.span)
  return sample=>{
    const out=[(sample.chroma-goalC)*6,sample.span-goalSpan,
      (sample.light-base.light)*.7]
    for(let i=0;i<7;i++){
      const w=7*Math.sqrt(weights[i]/sum)
      for(let j=0;j<2;j++)out.push(w*(sample.bands[i][j]-target[i][j]))
    }
    return out
  }
}

// Parameterize each wheel along and across its measured direction. A
// missing endpoint stays off. The bounds keep the movie's hue identifiable.
function controls(look){
  const axes=[]
  for(const i of [0,2]){
    const strength=look.grade[i]
    if(strength<.0001)continue
    const max=Math.min(.08,strength*1.8+.003)
    axes.push({id:i,step:strength+.009<=max?.009:-Math.min(.009,strength),min:-.92*strength,max:max-strength})
    const shift=Math.min(.008,.45*strength)
    axes.push({id:i+1,step:shift,min:-shift,max:shift})
  }
  for(const i of [0,1]){
    const value=look.tone[i],lo=i?-.28:-1,hi=i?.28:.4,h=i?.08:.15
    axes.push({id:4+i,step:value+h>hi?-h:h,min:Math.max(lo-value,-2*h),max:Math.min(hi-value,2*h)})
  }
  const make=steps=>{
    const delta=Array(6).fill(0)
    axes.forEach(({id,step},k)=>delta[id]=steps[k]*step)
    const grade=[...look.grade]
    for(const i of [0,2]){
      const x=grade[i]+delta[i],y=clamp(delta[i+1],-.6*x,.6*x)
      grade[i]=Math.min(.08,Math.hypot(x,y))
      grade[i+1]=(grade[i+1]+Math.atan2(y,x)*180/Math.PI+360)%360
    }
    return {grade,tone:look.tone.map((x,i)=>Math.round((x+delta[4+i])*1000)/1000)}
  }
  return {axes,make}
}

// Box-constrained local least squares in units of measured probe steps.
// Ridge penalty damps responses lost to quantization or nearly collinear.
function solve(axes,columns,residual){
  const x=axes.map(()=>0),r=residual.slice()
  for(let sweep=0;sweep<14;sweep++){
    let maxMove=0
    for(const [k,{step,min,max}] of axes.entries()){
      const col=columns[k],reg=.00003
      const d=-(dot(col,r)+reg*x[k])/(dot(col,col)+reg)
      const next=clamp((x[k]+d)*step,min,max)/step
      for(let j=0;j<r.length;j++)r[j]+=col[j]*(next-x[k])
      maxMove=Math.max(maxMove,Math.abs(next-x[k]))
      x[k]=next
    }
    if(maxMove<.001)break
  }
  return x
}

export async function adaptStyle(style,index,before,current,probe,verify,mix=100){
  const look=style?.levels?.[index]
  if(!look||!Number.isFinite(mix)||mix<=0||mix>100)throw Error('请先选取风格挡位并调高配方比例')
  const residual=objective(style,index,before,mix)
  const cost=m=>Math.hypot(...residual(m))
  const initialCost=cost(current)
  const best={recipe:null,value:current,initialCost,cost:initialCost}
  if(before.span<.025||initialCost<.003)return best
  const {axes,make}=controls(look)
  const center=residual(await probe(look)),columns=[]
  for(let k=0;k<axes.length;k++){
    const step=axes.map((_,i)=>Number(i===k))
    columns.push(sub(residual(await probe(make(step))),center))
  }
  const move=solve(axes,columns,center)
  if(Math.hypot(...move)<.01)return best
  for(const t of [1,.5]){
    const recipe=make(move.map(x=>x*t))
    const value=await verify(recipe)
    const c=cost(value)
    if(value.bright>before.bright+.003||value.black>before.black+.003||
      Math.abs(value.light-before.light)>.045||c>=best.cost||c+.001>=initialCost)continue
    Object.assign(best,{recipe,value,cost:c})
  }
  return best
}
