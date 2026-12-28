// SPDX-License-Identifier: GPL-3.0-or-later
// Real Modivi recordings, visible without choosing a chapter.
const sceneIds=['updates','conflicts','settings','sharing','map','restore']
const expandMark='<svg class="icon" aria-hidden="true" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 9V4h5m6 0h5v5m0 6v5h-5m-6 0H4v-5"/></svg>'
function storyNav(all=false){
 const links=[['updates',T('Mods','Моды')],['worlds',T('Worlds','Миры')],['sharing',T('Sharing','Обмен')]]
 if(all)links.splice(2,0,['advancements',T('Advancements','Достижения')],['map',T('World trim & undo','Обрезка и возврат')],['settings',T('Mod settings','Настройки модов')])
 return links.map(([id,title])=>anchor(id,title)).join('')
}
function content(i){
 const [file,doc,,heading,text]=chapters()[i]
 const labels=[
  T('Updates & versions','Обновления и версии'),
  T('Before launch','Перед запуском'),
  T('Mod settings','Настройки модов'),
  T('Sharing','Обмен сборками'),
  T('World map','Карта мира'),
  T('Backups','Резервные копии')]
 const titles=[T('Update your mods in one go','Обнови моды разом'),heading,
  T('Change a setting without opening a file','Настрой мод без правки файлов'),heading,
  T('Trim unused terrain','Уменьши размер мира'),T('Undo a trim','Отмени обрезку')]
 const notes=[text,
  T('See which library is missing or which mod needs a different version. Review the proposed downloads and replacements before applying them.','На главной видно, какой библиотеки не хватает и какому моду нужна другая версия. Посмотри, что Modivi предлагает скачать и заменить, прежде чем подтвердить.'),
  T('Type part of a setting’s name to find it across your mods. For supported formats, compare the old and new values right in Modivi.','Введи часть названия, чтобы найти настройку среди всех модов. Для поддерживаемых форматов можно изменить значение и сравнить его с прежним прямо в Modivi.'),
  T('Share Modrinth versions as a picture in chat. On the same network, send the files over Wi-Fi. To include a world, export a .mrpack file.','Отправь в чат картинку со списком версий с Modrinth. В одной сети передай сами файлы по Wi-Fi. Чтобы добавить мир, сохрани сборку в .mrpack.'),
  T('See where players spent time. Check the red area for builds before trimming. Minecraft will regenerate the removed terrain.','Посмотри, где игроки проводили время. Перед обрезкой проверь, нет ли построек в красной зоне. Игра создаст эти участки заново.'),
  T('Find the trim in your history and restore the original files. This works while you have the complete backup, which also takes disk space.','Найди обрезку в истории и верни исходные файлы. Для этого нужна полная резервная копия. Она тоже занимает место на диске.')]
 const guides=[
  T('Choosing and pinning versions','Выбор и закрепление версий'),
  T('What Modivi checks','Что проверяет Modivi'),
  T('Settings and supported files','Настройки и форматы файлов'),
  T('Ways to share a modpack','Способы передачи сборки'),
  T('How trimming works','Как работает обрезка'),
  T('Restoring a backup','Возврат из копии')]
 return {id:sceneIds[i],file,doc,title:titles[i],label:labels[i],text:notes[i],guide:guides[i]}
}
function showRecord(i){
 const {id,file,title}=content(i)
 const desc=T('Recording from Modivi','Запись из Modivi')
 const label=T('Enlarge recording','Увеличить запись')+' · '+title
 return `<div class="recording" role="group" aria-label="${desc} · ${title}">
  <video data-key="${id}" class="loop" data-file="${file}" poster="${md+file}.webp" muted playsinline preload="none" tabindex="-1" aria-label="${title}"></video>
  <div class="playline">
   ${act('loop-'+id,icon('play',15),'loopBtn','aria-label="'+T('Play','Воспроизвести')+'"')}
   <input type="range" min="0" max="1000" value="0" aria-label="${T('Seek','Перемотать')} · ${title}">
   ${ico('restart-'+i,'history',T('Replay','С начала')+' · '+title)}
   ${act('enlarge-'+i,expandMark,'ic','title="'+label+'" aria-label="'+label+'"')}
  </div></div>`
}
function storyPart(i,reverse=false){
 const {id,doc,title,label,text,guide}=content(i)
 const art=['water','honey','amethyst','grass']
 return `<section tabindex="-1" id="${id}" class="storyPart wrap ${reverse?'reverse':''}">
 <div class="featureCopy"><div class="topic">${block(art[i])}${label}</div>
 <h2>${title}</h2>
 ${i===2?'<div class="keystroke"><kbd>Ctrl</kbd> + <kbd>K</kbd> <span>'+T('Search in Modivi','Поиск в Modivi')+'</span></div>':''}
 <p>${text}</p>
 ${i===3?`<div class="formatLine">${T('Prism Launcher and the Modrinth App also support .mrpack.','Формат .mrpack также поддерживают Prism Launcher и Modrinth App.')}</div>`:''}
 ${docLink(doc,guide)}
 </div>
 ${showRecord(i)}
 </section>`
}
function modStories(){
 return `<div class="modStories">${storyPart(0)}${storyPart(1,true)}</div>`
}
// What was done in a world: two windows of Modivi, each opening full size.
function deedPart(name,title,text,alt,guide){
 const file=docs+'screenshots/'+lang()+'-'+name+'.webp'
 return `<section class="trimStep"><h2>${title}</h2><p>${text}</p>
 <a class="recording still" href="${file}" target="_blank" rel="noopener"><img src="${file}" loading="lazy" alt="${alt}"></a>
 ${docLink('worlds',guide)}</section>`
}
function deeds(){
 return `<section class="deeds" tabindex="-1" id="advancements"><div class="wrap">
 <div class="overline">${icon('cup',18)}${T('Advancements and recap','Достижения и итоги')}</div>
 <div class="trimBoth">
 ${deedPart('advancements',T('See what is left to do','Узнай, что осталось сделать'),
  T('Advancements of the game and its mods, for every player in the world. Each missing mob, biome or item is listed.','Достижения игры и модов у каждого игрока мира. Видно, каких мобов, биомов или вещей ещё не хватает.'),
  T('Advancements of a world: what is almost done and which monsters are missing','Достижения мира: что почти готово и каких мобов не хватает'),
  T('How advancements are counted','Как считаются достижения'))}
 ${deedPart('recap',T('Sum up your world in a picture','Собери итоги мира в картинку'),
  T('Modivi finds a view of your world, and you choose the numbers and advancements. Send the picture to friends or save it.','Modivi найдёт красивый вид, а ты выбери цифры и достижения. Отправь картинку друзьям или сохрани её.'),
  T('World recap: the picture, its numbers and backgrounds','Итоги мира: картинка, цифры и фоны'),
  T('What goes into a recap','Что попадает в итоги'))}
 </div></div></section>`
}
function trimPart(i){
 const {id,title,text,doc,guide}=content(i)
 return `<section class="trimStep" tabindex="-1" id="${i===4?'trim-preview':id}">
 <h2>${title}</h2><p>${text}</p>
 ${showRecord(i)}
 ${docLink(doc,guide)}</section>`
}
function moreStories(){
 const mb=T('MB','МБ')
 const articles=[
  ['pick-mods','cube',T('Picking your first mods','Первые моды'),T('Choose what you want to improve and review a suggested set.','Выбери, что хочется улучшить в игре, и посмотри предложенные моды.')],
  ['crashes','warn',T('Why did the game crash?','Почему игра вылетела?'),T('Find the mods mentioned in a report and see what changed since the last successful launch.','Узнай, какие моды упомянуты в отчёте и что изменилось после удачного запуска.')],
  ['together','globe',T('Joining a server','Подключение к серверу'),T('Check the game version and which mods a Forge server requires.','Узнай версию игры на сервере и список модов, которые требует сервер Forge.')]
 ]
 return `<section class="trimStory" tabindex="-1" id="map"><div class="wrap">
 <div class="overline">${icon('map',17)}${T('World map · Journey','Карта мира · Journey')}</div>
 <div class="estimateStrip"><div>${T('Estimated terrain size','Прогноз размера местности')}</div>
 ${[T('Original','До обрезки'),T('Normal','Обычно'),T('Very strong','Очень сильно')].map((s,i)=>`<div class="dataPoint"><small>${s}</small><b>${['349','≈190','≈17'][i]} ${mb}</b><i><span style="width:${[100,54.4,4.9][i]}%"></span></i></div>`).join('')}
 </div>
 <div class="trimBoth">${trimPart(4)}${trimPart(5)}</div></div></section>
 <div class="daily">${storyPart(2)}${storyPart(3,true)}</div>
 <section class="wrap further"><h2>${T('More in the guides','Ещё в справке')}</h2>
 <div>${articles.map(([doc,sym,title,detail])=>ext('guides/'+lang()+'-'+doc+'.html',icon(sym,23)+'<div><b>'+title+'</b><span>'+detail+'</span></div>'+icon('out',17))).join('')}</div>
 </section>`
}
// A single source of motion. In the side-by-side view, let the trim finish
// before starting its undo. User selections stay in control while in view.
let focusedClip,manualChoice,frameRequest
function storyVideos(){return Array.from(root.querySelectorAll('video.loop'))}
function setScene(v){
 if(focusedClip && focusedClip!==v)focusedClip.pause()
 focusedClip=v
 if(v && v.paused)toggleLoop(v,true)
}
function chooseScene(){
 if(document.hidden||dialog.open){setScene(null);return}
 const vh=window.innerHeight
 const visible=storyVideos().map(v=>{
  const {top,bottom,height}=v.getBoundingClientRect()
  const fraction=Math.max(0,Math.min(bottom,vh)-Math.max(0,top))/Math.min(vh,height)
  const distance=Math.abs((top+bottom)/2-vh/2)
  return {v,fraction,distance}
 })
 if(manualChoice&&!visible.some(e=>e.v===manualChoice&&e.fraction>.22))manualChoice=null
 const best=visible.filter(e=>e.fraction>.46).sort((a,b)=>a.distance-b.distance)[0]?.v
 const candidate=manualChoice||best
 const play=candidate&&!stopped.has(candidate.dataset.key)&&(manualChoice||!quiet())
 setScene(play?candidate:null)
}
function scheduleScene(){
 if(frameRequest)return
 frameRequest=requestAnimationFrame(()=>{frameRequest=0;chooseScene()})
}
function bindStory(){
 setScene(null)
 manualChoice=null
 watchers?.disconnect()
 watchers=new IntersectionObserver(scheduleScene,{threshold:[0,.25,.5,.75,1]})
 storyVideos().forEach(v=>{
  watchers.observe(v)
  v.addEventListener('pause',()=>syncLoop(v))
  v.addEventListener('play',()=>syncLoop(v))
  if(v.dataset.key!=='village'){
   const bar=v.closest('.recording').querySelector('input')
   v.addEventListener('timeupdate',()=>{if(v.duration)bar.value=1000*v.currentTime/v.duration})
   v.addEventListener('click',()=>switchScene(v))
   v.addEventListener('ended',()=>{
    if(focusedClip!==v||quiet())return
    if(v.closest('.trimBoth')){
      const [a,b]=v.closest('.trimBoth').querySelectorAll('video')
      const other=v===a?b:a
      const pos=other.getBoundingClientRect()
      if(pos.top>=0&&pos.bottom<=innerHeight&&!stopped.has(other.dataset.key)){
       manualChoice=other
       setScene(other)
       return
      }
    }
    v.currentTime=0
    toggleLoop(v,true)
   })
  }
  syncLoop(v)
 })
 scheduleScene()
}
function switchScene(v,fromStart=false){
 manualChoice=v
 if(fromStart||v.paused){
  stopped.delete(v.dataset.key)
  if(fromStart)v.currentTime=0
  setScene(v)
 }else{
  stopped.add(v.dataset.key)
  setScene(null)
 }
}
function enlarge(i){
 const item=content(i)
 const embedded=root.querySelector('[data-key="'+item.id+'"]')
 const resume=!embedded.paused
 const time=embedded.currentTime
 setScene(null)
 dialog.className='trailer expandedClip'
 dialog.innerHTML=`<div class="dialoghead"><h2 id="modal-title">${item.title}</h2>${ico('done','cross',T('Close','Закрыть'))}</div>
 <video playsinline controls muted preload="none" poster="${md+item.file}.webp" aria-label="${item.title}"></video>
 <p>${item.text}</p>${docLink(item.doc,item.guide)}`
 const player=dialog.querySelector('video')
 player.muted=true
 player.loop=!quiet()
 player.src='assets/'+item.file+'.mp4'
 player.currentTime=time
 dialog.showModal()
 player.play().catch(()=>{})
 dialog.addEventListener('close',()=>{
  if(embedded.src && player.currentTime>0)embedded.currentTime=player.currentTime
  if(resume&&embedded.isConnected&&!quiet())manualChoice=embedded
  scheduleScene()
 },{once:true})
}
function storyAction(k,n){
 if(k.startsWith('jump-')){
   const section=document.getElementById(sceneIds[n])
   const clip=section.querySelector('video')
   section.focus({preventScroll:true})
   section.scrollIntoView({block:'start',behavior:quiet()?'instant':'smooth'})
   if(!quiet()){
    manualChoice=clip
    stopped.delete(clip.dataset.key)
    clip.currentTime=0
   }
 }else if(k.startsWith('loop-')){
   switchScene(root.querySelector('[data-key="'+k.slice(5)+'"]'))
 }else if(k.startsWith('restart-')){
   switchScene(root.querySelector('[data-key="'+sceneIds[n]+'"]'),true)
 }else if(k.startsWith('enlarge-')){
   enlarge(n)
 }else return false
 return true
}
window.addEventListener('scroll',scheduleScene,{passive:true})
window.addEventListener('resize',scheduleScene)
document.addEventListener('input',e=>{
 const bar=e.target
 if(!bar.matches('.playline input'))return
 const v=bar.closest('.recording').querySelector('video')
 manualChoice=v
 if(v.paused)stopped.add(v.dataset.key)
 loadLoop(v)
 const seek=()=>{v.currentTime=Number(bar.value)/1000*v.duration}
 if(v.readyState)seek()
 else v.addEventListener('loadedmetadata',seek,{once:true})
 chooseScene()
})
