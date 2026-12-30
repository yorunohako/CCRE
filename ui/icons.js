// 20 px outline icons share a stroke weight in all panels.
const shapes = {
  plus:'M10 3v14M3 10h14', minus:'M3 10h14',menu:'M3 5h14M3 10h14M3 15h14',
  close:'M5 5l10 10M15 5 5 15',
  file:'M5 2h7l4 4v12H5zM12 2v5h4', save:'M3 2h11l3 3v13H3zM6 2v6h8V2M6 18v-7h8v7',
  folder:'M2 5h6l2 2h8v10H2zM2 9h16',upload:'M3 12v5h14v-5M10 13V2M5 7l5-5 5 5',
  import:'M3 13v4h14v-4M10 2v10M6 8l4 4 4-4',
  remove:'M3 5h14M5 5l1 13h8l1-13M8 5V2h4v3M8 8v7M12 8v7',
  undo:'M3 9h9a5 5 0 0 1 0 10H7M8 4 3 9l5 5',
  redo:'M17 9H8a5 5 0 0 0 0 10h5M12 4l5 5-5 5',
  reset:'M4 4v5h5M4 9a7 7 0 1 1 1.3 5',
  search:'M14 14 18 18M15 9A6 6 0 1 1 3 9a6 6 0 1 1 12 0',
  monitor:'M2 3h16v11H2zM10 14v3M6 17h8',
  video:'M2 3h16v14H2zM5 3v14M15 3v14M2 7h3M2 11h3M2 14h3M15 7h3M15 11h3M15 14h3',
  scopes:'M2 2v15h16M4 13l3-7 3 6 2-9 2 10 4-5',
  grade:'M10 2a8 8 0 1 1 0 16 8 8 0 0 1 0-16M10 2v16M10 5a5 5 0 0 1 0 10',
  eye:'M1 10Q10-2 19 10 10 22 1 10zM13 10a3 3 0 1 1-6 0 3 3 0 1 1 6 0',
  bypass:'M3 3l14 14M2 10q8-11 16 0-8 11-16 0M13 10a3 3 0 1 1-6 0 3 3 0 1 1 6 0',
  marker:'!M5 3h10v9l-5 5-5-5z',markIn:'M14 2H8v16h6M8 10h5',markOut:'M6 2h6v16H6M12 10H7',
  gotoIn:'M3 3v14M17 10H4M10 4l-6 6 6 6',gotoOut:'M17 3v14M3 10h13M10 4l6 6-6 6',
  prev:'!M3 3h2v14H3zM16 3 6 10l10 7z',next:'!M15 3h2v14h-2zM4 3l10 7-10 7z',
  play:'!M5 2v16l12-8z',stop:'!M4 4h12v12H4z',loop:'M16 8V5H5a3 3 0 0 0-3 3v3M12 2l4 3-4 3M4 12v3h11a3 3 0 0 0 3-3V9M8 12l-4 3 4 3',
  addClip:'M2 4h16v12H2zM10 7v6M7 10h6M5 4v12M15 4v12',
  pin:'M7 2h6M8 2 7 8l-3 3v1h12v-1l-3-3-1-6M10 12v6',
  compare:'M2 4h7v12H2zM11 4h7v12h-7zM5 10h1M14 10h1',
  photo:'M2 3h16v14H2zM2 14l4-4 4 4 3-3 5 5M14.5 7a1.5 1.5 0 1 1-3 0 1.5 1.5 0 1 1 3 0',
  crop:'M5 2v13h13M2 5h13v13M14 6 6 14',expand:'M3 8V3h5M12 3h5v5M17 12v5h-5M8 17H3v-5',
  range:'M7 3H3v14h4M13 3h4v14h-4M6 10h8M8 7l-2 3 2 3M12 7l2 3-2 3',
  split:'M4 2l12 16M16 2 4 18M8 5a3 3 0 1 1-6 0 3 3 0 1 1 6 0M18 5a3 3 0 1 1-6 0 3 3 0 1 1 6 0',
  list:'M2 4h2M7 4h11M2 10h2M7 10h11M2 16h2M7 16h11',
  grid:'M2 3h7v6H2zM11 3h7v6h-7zM2 11h7v6H2zM11 11h7v6h-7z',
  wrench:'M17 6a5 5 0 0 1-6 6l-6 6-3-3 6-6a5 5 0 0 1 6-6l-3 3 3 3z',
  right:'M7 4l6 6-6 6',down:'M4 7l6 6 6-6',check:'M3 10l5 5L17 5',
  help:'M10 2a8 8 0 1 1 0 16 8 8 0 1 1 0-16M7 7a3 3 0 1 1 5 2l-2 2v1M10 15v.1',
  info:'M10 2a8 8 0 1 1 0 16 8 8 0 1 1 0-16M10 9v5M10 6v.1',
  clock:'M10 2a8 8 0 1 1 0 16 8 8 0 0 1 0-16M10 5v5l4 2',
  picker:'M14 3a2 2 0 0 1 3 3l-4 4-3-3zM8 6l6 6M9 8l-6 6-1 4 4-1 6-6',
  bars:'M4 3v14M10 3v14M16 3v14M2 7h4M8 12h4M14 8h4',
  target:'M2 10h5M10 2v5M10 13v5M13 10h5M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0',
  film:'M2 4h16v12H2zM7 4v12M13 4v12M2 7h5M2 13h5M13 7h5M13 13h5',
  bookmark:'M5 2h10v16l-5-4-5 4z',flash:'M11 2 4 11h5l-1 7 8-10h-6z',
  fit:'M2 5v10M18 5v10M5 10h10M8 7l-3 3 3 3M12 7l3 3-3 3',
}
export const icon=(name,n=17)=>{
  const data=shapes[name]||shapes.info
  return `<svg width="${n}" height="${n}" viewBox="0 0 20 20" fill="${data[0]==='!'?'currentColor':'none'}" stroke="currentColor" stroke-width="${data[0]==='!'?0:1.45}" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="${data.replace('!','')}"/></svg>`
}
export const btn=(act,title,symbol=act,n=17,cls='')=>`<button type="button" data-action="${act}" aria-label="${title}" title="${title}" class="icon ${cls}">${icon(symbol,n)}</button>`
export const esc=v=>String(v??'').replace(/[&<>'"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;',"'":'&#39;','"':'&quot;'}[c]))
export const $=s=>document.querySelector(s)
export const $$=s=>[...document.querySelectorAll(s)]
export const clamp=(v,l,h)=>Math.max(l,Math.min(h,v))
export const color=rgb=>'rgb('+rgb.join(',')+')'
export const hex=rgb=>'#'+rgb.map(n=>Number(n).toString(16).padStart(2,'0')).join('').toUpperCase()
export const nfmt=(v,k=2)=>Number.isFinite(v)?v.toFixed(k):'—'
export const pct=(v,k=1)=>nfmt(v*100,k)+'%'
export const tc=(seconds,fps=24)=>{
  const safe=Math.max(0,Number(seconds)||0), rate=Math.max(1,Math.round(fps)), f=Math.round(safe*fps)
  return [Math.floor(f/rate/3600),Math.floor(f/rate/60)%60,Math.floor(f/rate)%60,f%rate].map(n=>String(n).padStart(2,'0')).join(':')
}
export const parseTime=(v,fps=24)=>{
  if(/^\d+(\.\d+)?$/.test(v))return Number(v)
  const p=v.split(':')
  if(p.length<2||p.length>4||p.some(n=>!/^\d{1,3}$/.test(n)))return NaN
  const frame=p.length===4?Number(p.pop()):null
  if(p.slice(1).some(s=>Number(s)>59)||frame>=Math.round(fps))return NaN
  const seconds=p.reduce((a,s)=>a*60+Number(s),0)
  return frame===null?seconds:(seconds*Math.round(fps)+frame)/fps
}
export const nextFrame=()=>new Promise(resolve=>requestAnimationFrame(resolve))
export function drag(event,move,finish){
  event.preventDefault()
  const id=event.pointerId
  const update=e=>{if(e.pointerId===id)move(e)}
  const end=e=>{
    if(e.pointerId!==id)return
    window.removeEventListener('pointermove',update)
    window.removeEventListener('pointerup',end)
    window.removeEventListener('pointercancel',end)
    finish?.(e)
  }
  window.addEventListener('pointermove',update)
  window.addEventListener('pointerup',end)
  window.addEventListener('pointercancel',end)
}
