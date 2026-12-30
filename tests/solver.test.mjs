import assert from 'node:assert/strict'
import test from 'node:test'
import {adaptStyle,styleMeter} from '../ui/style.js'

// Isolate a shadow cast and contrast. The simulated preview has no highlight wheel.
const bands=(a,b=0)=>Array.from({length:7},(_,i)=>i<3?[a,b]:[0,0])
const level={grade:[.03,0,0,0],tone:[0,0],bands:bands(.012)}
const film={chroma:.02,span:.5,weights:Array(7).fill(1),levels:[level]}
const photo=cast=>({chroma:.02,span:.5,light:.5,black:0,bright:0,
  bands:bands(cast),weights:Array(7).fill(1)})
const preview=base=>({grade:[strength,hue],tone:[,contrast]})=>{
  const d=.4*strength,angle=hue*Math.PI/180
  return {...base,span:base.span+contrast,
    bands:bands(base.bands[0][0]+d*Math.cos(angle),d*Math.sin(angle))}
}

test('the same film reduces a matching cast and compensates an opposing cast',async()=>{
  for(const cast of [.012,-.012]){
    const base=photo(cast),render=preview(base),current=render(level)
    const inputs=structuredClone([film,base,current])
    const best=await adaptStyle(film,0,base,current,render,render)
    assert.ok(best.cost<best.initialCost)
    assert.ok((best.recipe.grade[0]-level.grade[0])*cast<0)
    assert.equal(best.recipe.grade[2],0)
    assert.deepEqual(best.value,render(best.recipe))
    assert.deepEqual([film,base,current],inputs)
  }
})

test('a flat original needs no darkroom probes',async()=>{
  const base=styleMeter(Uint8Array.of(195,140,90,255))
  const best=await adaptStyle(film,0,base,base,assert.fail,assert.fail)
  assert.equal(best.recipe,null)
  assert.equal(best.value,base)
})

test('without supported color bands contrast can improve without changing hue',async()=>{
  const base=styleMeter(Uint8Array.of(0,0,25,244,244,0),3)
  assert.ok(base.weights.every(w=>w===0))
  const render=preview(base)
  const best=await adaptStyle({...film,chroma:base.chroma},0,base,render(level),render,render)
  assert.ok(best.cost<best.initialCost)
  assert.ok(best.recipe.tone[1]<0)
  assert.deepEqual(best.recipe.grade,level.grade)
})

test('an improved probe cannot override a rejected full-size preview',async()=>{
  const base=photo(.012),render=preview(base)
  for(const [key,delta] of [['black',.004],['bright',.004],['light',.046]]){
    // Better than the initial preset, still outside the original edit's limit.
    const current={...render(level),[key]:base[key]+2*delta}
    const verify=r=>({...render(r),[key]:base[key]+delta})
    const best=await adaptStyle(film,0,base,current,render,verify)
    assert.equal(best.recipe,null,key)
    assert.equal(best.value,current)
    assert.equal(best.cost,best.initialCost)
  }
})

test('a lost darkroom connection propagates instead of accepting a probe',async()=>{
  const base=photo(.012),render=preview(base)
  const verify=async()=>{throw Error('disconnected')}
  await assert.rejects(adaptStyle(film,0,base,render(level),render,verify),/disconnected/)
})
