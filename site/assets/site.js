const $=s=>document.querySelector(s)
const icons={down:'M12 3v12m-5-5 5 5 5-5M4 15v5h16v-5',book:'M12 6Q8 3 2 5v14q6-2 10 1 4-3 10-1V5q-6-2-10 1v14',menu:'M3 7h18M3 16h18',copy:'M9 9H21V21H9Z M5 15H3V3H15V5',code:'M7 7l-5 5 5 5M17 7l5 5-5 5M14 4l-4 16',spark:'M10 3C11 9 12 11 18 12C12 13 11 15 10 21C9 15 8 13 2 12C8 11 9 9 10 3Z M19 2V8 M16 5H22',layout:'M2 4h20v16H2zM2 9h20M8 9v11',term:'M2 4h20v16H2zM6 9l3 3-3 3M12 15h5',arrow:'M4 12h16m-6-6 6 6-6 6',zoom:'M3 9V4H8 M16 4H21V9 M21 15V20H16 M8 20H3V15'}
document.querySelectorAll('[data-i]').forEach(el=>el.innerHTML='<svg aria-hidden="true" width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="'+icons[el.dataset.i]+'"/></svg>')
document.querySelectorAll('[data-pkg]').forEach(el=>{
 const [name,mb]=packages[el.dataset.pkg]
 el.href=new URL(name,el.href).href
 const size=document.createElement('span');size.textContent=mb+' MB';el.append(size)
})
$('#mobile').onclick=()=>$('#mobile').setAttribute('aria-expanded',$('#menu').classList.toggle('open'))
$('nav').addEventListener('click',e=>{if(e.target.closest('a')){$('#menu').classList.remove('open');$('#mobile').setAttribute('aria-expanded','false')}})
const examples=[
'naam <- Asha\nscore = 92\n\nagar score >= 80 toh\n    likho - Great work, {naam}!',
'naam <- Asha\nank = 92\n\nagar ank >= 80 toh\n    likho - Shabash, {naam}!',
'name = "Asha"\nscore = 92\n\nif score >= 80:\n    print("Great work, " + name + "!")']
let current=0
const buttons=[...document.querySelectorAll('#dialects button')]
function show(idx){
 current=idx
 buttons.forEach((b,i)=>b.setAttribute('aria-pressed',i===idx))
 $('#sample').innerHTML=examples[idx].split('\n').map((s,i)=>'<b>'+(i+1)+'</b>'+s.replaceAll('&','&amp;').replaceAll('<','&lt;').replace(/"[^"]*"|\b(?:agar|toh|if|likho|print)\b|\d+|Asha|(?:Great work|Shabash), \{naam\}!/g,x=>/^(agar|toh|if)$/.test(x)?'<strong>'+x+'</strong>':/^(likho|print)$/.test(x)?'<u>'+x+'</u>':'<span>'+x+'</span>')).join('\n')
 $('#result').textContent=idx===1?'Shabash, Asha!':'Great work, Asha!'
}
buttons.forEach((b,i)=>b.onclick=()=>show(i));show(0)
const copy=$('#copycode'),old=copy.innerHTML
let timer
copy.onclick=async()=>{
 try{await navigator.clipboard.writeText(examples[current])}
 catch{let t=document.createElement('textarea');t.value=examples[current];document.body.append(t);t.select();const ok=document.execCommand('copy');t.remove();if(!ok){window.prompt('Copy the code',examples[current]);return}}
 copy.textContent='Copied';clearTimeout(timer);timer=setTimeout(()=>copy.innerHTML=old,1500)
}
const dialog=$('dialog');$('#zoom').onclick=()=>dialog.showModal()
dialog.onclick=e=>{if(e.target!==dialog.querySelector('img'))dialog.close()}
const intro=$('.intro'),keycap=$('.art img')
const motion=matchMedia('(prefers-reduced-motion:no-preference) and (hover:hover)')
intro.addEventListener('pointermove',e=>{
 if(!motion.matches)return
 const box=intro.getBoundingClientRect()
 keycap.style.setProperty('--rx',(0.5-(e.clientY-box.top)/box.height)*9+'deg')
 keycap.style.setProperty('--ry',(e.clientX/box.width-.5)*10+'deg')
})
intro.onpointerleave=()=>['--rx','--ry'].forEach(prop=>keycap.style.removeProperty(prop))
document.querySelectorAll('.downloadGrid article').forEach(card=>{
 card.onpointermove=e=>{
  if(!motion.matches)return
  const box=card.getBoundingClientRect()
  card.style.setProperty('--mx',e.clientX-box.left+'px')
  card.style.setProperty('--my',e.clientY-box.top+'px')
 }
})
const sections=[...document.querySelectorAll('main section[id]')]
function progress(){
 const total=document.documentElement.scrollHeight-innerHeight
 $('#pageMeter').style.setProperty('--read',Math.min(1,Math.max(0,scrollY/(total||1))))
 const section=sections.filter(s=>s.getBoundingClientRect().top<innerHeight*.38).pop()
 document.querySelectorAll('#menu a').forEach(a=>a.setAttribute('aria-current',a.hash==='#'+section?.id))
}
addEventListener('scroll',progress,{passive:true})
addEventListener('resize',progress)
addEventListener('load',progress)
if('IntersectionObserver' in window && !location.hash){
 const observer=new IntersectionObserver(entries=>entries.forEach(({target,isIntersecting})=>{
  if(isIntersecting){target.classList.add('rise');observer.unobserve(target)}
 }))
 document.querySelectorAll('.editor,.stage,.downloadGrid').forEach(el=>{
  if(el.getBoundingClientRect().top>innerHeight)observer.observe(el)
 })
}

