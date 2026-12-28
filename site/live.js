// SPDX-License-Identifier: GPL-3.0-or-later
// Small, silent in-page previews. The two complete films still load on explicit request.
let placeIndex=0
const stopped=new Set()
let watchers
function downloadButton(){
 const text=icon('save',19)+T('Download Modivi','Скачать Modivi'),note='aria-describedby="release-note"'
 const ask=act('get',text,'btn primary download',note)
 return byOs(release.version?exeLink(text,note):ask,ask)
}
function releaseNote(){
 if(!release.version)return T('First release in preparation','Первый выпуск готовится')+' <i>·</i> Windows 10 / 11 <i>·</i> 64-bit'
 return byOs(`Windows 10 / 11 <i>·</i> 64-bit <i>·</i> ${act('get',otherSystems(),'ref')}<span class="unsigned">${T('The executable is currently unsigned. Windows may ask you to confirm.','Файл пока не подписан. Windows может спросить подтверждение.')}</span>`,'Windows 10 / 11 <i>·</i> Linux <i>·</i> macOS')
}
function revisedHome(){
 return `<section class="stage"><div class="wrap intro">
 <div class="pitch"><div class="overline"><span class="dot"></span>${T('Free & open source','Бесплатно · Открытый код')}</div>
 <h1>${T('A mod and world manager<br>for <em>Minecraft</em>','Менеджер модов и миров<br>для <em>Minecraft</em>')}</h1>
 <p>${T('Update mods, spot conflicts, explore saved worlds in 3D and back them up. Keep the launcher you already use for Java Edition.','Обновляй моды, находи конфликты, открывай миры в 3D и делай их копии. Modivi работает с твоим лаунчером Java Edition.')}</p>
 <div class="actions">${downloadButton()}${trailer()}</div>
 <small id="release-note">${releaseNote()}</small></div>
 <div class="collage">
 <button class="scene bigscene" data-do="world" aria-label="${T('Watch the 28-second world tour','Смотреть 28-секундный ролик о мире')}">
 <video class="loop" data-file="tour-loop" data-key="village" poster="assets/village.webp" muted playsinline loop preload="none" aria-hidden="true" tabindex="-1"></video>
 <span>${icon('play',16)}${T('3D in Modivi','3D в Modivi')} · 0:28</span></button>
 ${act('loop-village',icon('pause',16),'loopBtn','aria-label="'+T('Pause the 3D preview','Приостановить превью 3D')+'"')}
 <button class="scene listshot" data-do="jump-0" aria-label="${T('See a batch update','Посмотреть обновление модов')}"><img src="${md}update.webp" alt=""></button>
 <button class="scene mapshot" data-do="jump-4" aria-label="${T('See the trim preview','Посмотреть обрезку карты')}"><img src="assets/region.webp" alt=""><span>${icon('map',17)}${T('World map','Карта мира')}</span></button>
 <div class="floating grass">${block()}</div><div class="floating tiny">${block('amethyst')}</div>
 </div></div></section>${launchers()}
 ${modStories()}
 <section id="worlds" class="worldBand"><div class="wrap">
 <div class="worldHead"><div><div class="overline">${icon('map',18)}${T('Worlds in 3D','Миры в 3D')}</div>
 <h2>${T('Open a save without starting Minecraft','Загляни в мир без запуска Minecraft')}</h2></div>
 ${act('world',icon('play',16)+T('3D tour','Обзор 3D')+'<small>0:28</small>','btn film')}</div>
 <div id="stops">${stops()}</div>
 <div class="worldNote"><span>${T('In Survival, Fair play hides unexplored areas and limits slices by default.','В выживании «Честная игра» по умолчанию скрывает неизведанные места и ограничивает срезы.')}</span>${docLink('worlds',T('World guide','Справка о мирах'))}</div>
 </div></section>${deeds()}${moreStories()}`
}
function chapters(){
 return [
 ['update','my-mods',T('Updates','Обновления'),T('Update multiple mods at once','Обновляй моды разом'),T('Compare versions and choose which updates to install. Modivi checks for known conflicts and skips pinned and disabled mods.','Сравни версии и выбери обновления. Modivi проверит их на известные конфликты и пропустит закреплённые и выключенные моды.')],
 ['fix','check',T('Conflicts','Конфликты'),T('Catch problems before launch','Найди, что мешает запуску'),T('Spot a missing library or a mod built for another game version. Review the proposed fixes before applying them.','Узнай, какой библиотеки не хватает и какой мод рассчитан на другую версию игры. Проверь предложенные исправления перед установкой.')],
 ['settings','game-and-mods',T('Settings','Настройки'),T('Edit mod settings in Modivi','Настрой моды в Modivi'),T('Press Ctrl+K to find a setting. For supported formats, change the value and compare it with the old one before saving.','Нажми Ctrl+K и найди настройку. Для поддерживаемых форматов можно изменить значение прямо в программе и сравнить с прежним.')],
 ['share','together',T('Sharing','Обмен'),T('Send your modpack to a friend','Поделись сборкой'),T('Send a picture with a list of Modrinth versions in chat. Transfer files over Wi-Fi or include a world in a .mrpack file.','Отправь в чат картинку со списком версий с Modrinth. Передай файлы по Wi-Fi или добавь мир в файл .mrpack.')],
 ['map-en','worlds',T('World map','Карта'),T('See what a trim would remove','Проверь, что уберёт обрезка'),T('Red marks the terrain Minecraft will regenerate. Check for builds before confirming. The size estimate excludes the backup.','Красным показаны участки, которые игра создаст заново. Проверь, нет ли там построек. Резервная копия занимает дополнительное место.')],
 ['restore','history',T('Undo','Возврат'),T('Restore a world from history','Верни мир из копии'),T('Open “What Modivi changed”, find the trim and choose Undo. You can restore the files while the backup is complete.','Открой «Что менял Modivi», найди обрезку и подтверди возврат. Восстановление доступно, пока хранится полная резервная копия.')]
 ]
}
function stops(){
 const rows=places(),[name,title,detail,image]=rows[placeIndex]
 return `<div class="worldFrame ${placeIndex?'detail':''}">
 <img class="viewpic" src="${image}" loading="lazy" alt="${title}">
 ${placeIndex?act('stop-0',icon('back',16)+rows[0][0],'return'):rows.slice(1).map(([label,,,,sym],i)=>act('stop-'+(i+1),'<i>'+sprite(sym)+'</i><b>'+label+'</b>','pin marker'+i)).join('')}
 <div class="worldCaption"><b>${placeIndex?title:T('Where would you like to look?','Куда заглянем?')}</b><div>${placeIndex?detail:T('Select a marker to open a scene from the 3D viewer. The locations are illustrative.','Выбери метку, чтобы открыть кадр из 3D-просмотра. Расположение меток условное.')}</div></div>
 </div>
 <div class="waypoints" role="group" aria-label="${T('Locations','Места')}">${rows.map(([label,,,pic],i)=>act('stop-'+i,'<img alt="" loading="lazy" src="'+pic+'">'+label,'','aria-pressed="'+(i===placeIndex)+'"')).join('')}</div>`
}
function syncLoop(v){
 const a=$('[data-do=loop-'+v.dataset.key+']')
 if(!a)return
 let label=v.paused?T('Play preview','Запустить превью'):T('Pause preview','Приостановить превью')
 a.setAttribute('aria-label',label)
 a.title=label
 a.innerHTML=icon(v.paused?'play':'pause',16)
}
function loadLoop(v){
 if(!v.hasAttribute('src'))v.src='assets/'+v.dataset.file+'.mp4'
}
function toggleLoop(v,on){
 if(!on){v.pause();syncLoop(v);return}
 loadLoop(v)
 v.muted=true
 v.play().catch(()=>syncLoop(v))
}
function homeAction(key,n){
 if(!key.startsWith('stop-'))return storyAction(key,n)
 placeIndex=n
 replaceDemo('#stops',stops(),'.waypoints [aria-pressed=true]',places()[n].slice(1,3).join('. '))
 return true
}
document.addEventListener('visibilitychange',()=>chooseScene())
document.addEventListener('click',ev=>{
 const navLink=ev.target.closest('dialog.menu a[href^="#"]')
 if(!navLink)return
 ev.preventDefault()
 dialog.close()
 const id=navLink.hash.slice(1)
 const target=document.getElementById(id)
 if(target){
  target.tabIndex=-1
  target.focus({preventScroll:true})
  location.hash=id
  target.scrollIntoView({block:'start'})
 }
})
document.addEventListener('keydown',e=>{
 if(!e.target.matches('.playline input')||!['End','Home'].includes(e.key))return
 e.preventDefault()
 e.target.value=e.key==='End'?'999':'0'
 e.target.dispatchEvent(new Event('input',{bubbles:true}))
})
