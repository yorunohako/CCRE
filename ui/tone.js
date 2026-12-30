// The comparison is between two display-space statistics. Keep it out of the
// film inference and measure every candidate with the connected darkroom.
const table=Float64Array.from({length:256},(_,i)=>{
  const c=i/255
  return c<=.04045?c/12.92:((c+.055)/1.055)**2.4
})
const clamp=(x,lo,hi)=>Math.min(hi,Math.max(lo,x))
export function meter(bytes,channels=4,collect=null){
  const levels=new Uint32Array(256)
  const n=bytes.length/channels
  if(!n||!Number.isInteger(n)||![3,4].includes(channels))throw Error('无法测量这张照片')
  let chroma=0,light=0,black=0,bright=0
  for(let i=0;i<bytes.length;i+=channels){
    const r=table[bytes[i]],g=table[bytes[i+1]],b=table[bytes[i+2]]
    const l=Math.cbrt(.4122214708*r+.5363325363*g+.0514459929*b)
    const m=Math.cbrt(.2119034982*r+.6806995451*g+.1073969566*b)
    const s=Math.cbrt(.0883024619*r+.2817188376*g+.6299787005*b)
    const y=.2104542553*l+.793617785*m-.0040720468*s
    const a=1.9779984951*l-2.428592205*m+.4505937099*s
    const v=.0259040371*l+.7827717662*m-.808675766*s
    light+=y
    const c=Math.sqrt(a*a+v*v)
    chroma+=c
    if(collect)collect(y,a,v,c)
    levels[clamp(Math.round(y*255),0,255)]++
    const high=Math.max(bytes[i],bytes[i+1],bytes[i+2])
    if(high>=254)bright++
    if(high<=2)black++
  }
  const pct=q=>{
    const mark=Math.round(q*(n-1))
    let sum=0
    for(let i=0;i<256;i++)if((sum+=levels[i])>mark)return i/255
    throw Error('无法测量这张照片的明度分布')
  }
  return {chroma:chroma/n,span:pct(.95)-pct(.05),light:light/n,bright:bright/n,black:black/n}
}

// Match a typical frame rather than treating cuts between bright and dark
// scenes as contrast in a single frame. Each sampled time group votes once.
export function targetOf(report,group){
  const samples=new Map()
  const add=f=>{
    if(!f||!f.pixels)return
    let cell=samples.get(f.group)
    if(!cell)samples.set(f.group,cell={chroma:0,span:0,n:0})
    cell.chroma+=f.chroma;cell.span+=f.p95-f.p05;cell.n++
  }
  if(group)group.members.forEach(i=>add(report.frames[i]))
  else report.frames.forEach(add)
  if(!samples.size)return null
  let chroma=0,span=0
  for(const v of samples.values()){
    chroma+=v.chroma/v.n;span+=v.span/v.n
  }
  return {chroma:chroma/samples.size,span:span/samples.size}
}

export const distance=(m,t)=>Math.hypot(6*(m.chroma-t.chroma),m.span-t.span)
export function acceptable(m,origin,target){
  return m.black<=origin.black+.003 && m.bright<=origin.bright+.003 &&
    Math.abs(m.light-origin.light)<=.045 &&
    Math.abs(m.chroma-target.chroma)<=Math.abs(origin.chroma-target.chroma)+.002 &&
    Math.abs(m.span-target.span)<=Math.abs(origin.span-target.span)+.012 &&
    distance(m,target)+.003<distance(origin,target)
}

// Two local probes give a measured 2×2 response. Minimize the regularized
// residual inside the box, including optima on any of its four edges.
function propose(origin,goal,base,probes,limits){
  const a=probes.map(q=>
    [6*(q.value.chroma-base.chroma)/q.step,(q.value.span-base.span)/q.step])
  const h=[6*(goal.chroma-base.chroma),goal.span-base.span]
  const dot=(x,y)=>x[0]*y[0]+x[1]*y[1]
  const diag=a.map(c=>dot(c,c)+.0004)
  const e=a.map(c=>dot(c,h)),d=dot(a[0],a[1])
  const det=diag[0]*diag[1]-d*d
  const options=[[(e[0]*diag[1]-d*e[1])/det,(e[1]*diag[0]-d*e[0])/det]]
  const bounds=limits.map((l,i)=>l.map(v=>v-origin[i]))
  for(let k=0;k<2;k++)for(const edge of bounds[k]){
    const v=[0,0];v[k]=edge
    v[1-k]=(e[1-k]-d*edge)/diag[1-k]
    options.push(v)
  }
  let best=[0,0],cost=dot(h,h)
  for(const pair of options){
    const v=pair.map((x,i)=>clamp(x,...bounds[i]))
    const r=h.map((y,i)=>y-a[0][i]*v[0]-a[1][i]*v[1])
    const c=dot(r,r)+.0004*dot(v,v)
    if(c<cost){cost=c;best=v}
  }
  return best
}
export async function fitTone(start,target,read){
  const limits=[[-1,Math.max(.4,start[0])],[Math.min(-.25,start[1]),Math.max(.25,start[1])]]
  const initial=await read(start)
  const baseline={tone:start,value:initial}
  if(distance(initial,target)<=.006||initial.span<.025)return baseline
  const probes=[]
  let best=baseline
  const tested=[start]
  const evaluate=async tone=>{
    const value=await read(tone)
    tested.push(tone)
    if(acceptable(value,initial,target)&&distance(value,target)<distance(best.value,target))best={tone,value}
    return value
  }
  for(let k=0;k<2;k++){
    const key=k?'span':'chroma'
    let step=(k ? .09 : .15)*(target[key]>=initial[key]?1:-1)
    if(start[k]+step<limits[k][0]||start[k]+step>limits[k][1])step=-step
    const p=[...start];p[k]+=step
    probes.push({step,value:await evaluate(p)})
  }
  const move=propose(start,target,initial,probes,limits)
  for(const t of [1,.6,.28]){
    const p=move.map((v,i)=>clamp(Math.round((start[i]+v*t)*1000)/1000,...limits[i]))
    if(tested.some(q=>Math.abs(q[0]-p[0])+Math.abs(q[1]-p[1])<.0005))continue
    const value=await evaluate(p)
    if(best.value===value&&distance(value,target)<.02)break
  }
  return best
}
