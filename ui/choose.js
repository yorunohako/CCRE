import {fitTone,acceptable,distance} from './tone.js'

// A direct ratio can be a better proposal than a local derivative for a
// large change. Both are just proposals. Compare their full-resolution
// previews to the same current edit before changing either control.
export function ratio(start,origin,goal,mix) {
  const shifts=[[-1,Math.max(.4,start[0])],[Math.min(-.25,start[1]),Math.max(.25,start[1])]]
  const scale=mix/100
  return ['chroma','span'].map((key,i)=>{
    const ratio=goal[key]/Math.max(.001,origin[key])
    const v=((1+start[i]*scale)*ratio-1)/scale
    return Math.round(Math.min(shifts[i][1],Math.max(shifts[i][0],v))*1000)/1000
  })
}
export async function choose(start,origin,target,mix,probe,verify){
  let best={tone:start,value:origin,method:'initial'}
  if(!mix)return best
  const fit=await fitTone(start,target,probe)
  const initial=ratio(start,origin,target,mix)
  const tried=[start]
  for(const [method,tone]of [['fit',fit.tone],['ratio',initial]]){
    if(tried.some(v=>tone.every((x,j)=>v[j]===x)))continue
    tried.push(tone)
    const value=await verify(tone)
    if(acceptable(value,origin,target)&&distance(value,target)<distance(best.value,target)){
      best={tone,value,method}
    }
  }
  return best
}
