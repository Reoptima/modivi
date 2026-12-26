// SPDX-License-Identifier: GPL-3.0-or-later
const $=s=>document.querySelector(s),root=$('#root'),dialog=$('dialog')
const url=new URL(location.href)
const git='https://github.com/Reoptima/modivi',docs='../docs/',md=docs+'readme/',tube='https://www.youtube.com/watch?v=m1NgAE_-I2c'
const motion=matchMedia('(prefers-reduced-motion: reduce)')
let ru=(url.searchParams.get('lang')||document.documentElement.lang)==='ru',calm=url.searchParams.get('still')==='1',bold=url.searchParams.get('contrast')==='1'
let system=0
const T=(en,rus)=>ru?rus:en
const lang=()=>T('en','ru')
const quiet=()=>calm||motion.matches
const handheld=document.documentElement.dataset.on==='phone' // set by index.html before the page is painted
// The page has the words for every system, and live.css shows those for this one: the published page is drawn beforehand.
const byOs=(windows,other)=>`<span class="onWindows">${windows}</span><span class="elsewhere">${other}</span>`
const act=(k,text,cls='',extra='')=>`<button type="button" class="${cls}" data-do="${k}" ${extra}>${text}</button>`
const ico=(key,name,label,cls='')=>act(key,icon(name),'ic '+cls,`aria-label="${label}" title="${label}"`)
const ext=(link,text,cls='')=>`<a href="${link}" class="${cls}" target="_blank" rel="noopener noreferrer">${text}</a>`
const anchor=(id,text,cls='')=>`<a class="${cls}" href="#${id}">${text}</a>`
const trailer=(small=false)=>act(small?'world':'trailer',icon('play',18)+T('Watch trailer','Смотреть ролик')+'<small>'+(small?'0:28':'2:02')+'</small>','btn film')
const buildLabel=()=>T('Desktop builds','Версии для ПК')
const guides=()=>T('Guides','Справка')
const build=(cls='btn primary')=>act('get',icon('screen',18)+buildLabel(),cls)
const gh=()=>ext(git,icon('github')+'GitHub','navgit')
function header(){
 return `<a href="#main" class="skip">${T('Skip to content','К содержанию')}</a><header><div class="wrap nav">
 <a href="#top" class="brand" aria-label="${T('Modivi home','В начало')}">${logo()}</a>
 <nav>${storyNav()}${act('docs',guides())}${gh()}${supportLink()}</nav>
 <div class="navright">${act('lang',icon('globe',17)+T('RU','EN'),'locale','aria-label="'+T('На русском','Switch to English')+'"')}
 ${ico('prefs','prefs',T('Display settings','Настройки отображения'),'display')}
 ${build('btn primary get')+ico('menu','menu',T('Menu','Меню'),'hamb')}</div></div></header>`
}
function foot(){
 const builds=act('get',T('View builds','Посмотреть сборки')+icon('next'),'btn primary')
 return `<section class="getSection"><div class="wrap endcap">
 <div><div class="overline">${icon('screen',18)} ${T('Desktop app','Для компьютера')}</div><h2>${release.version?T('Download Modivi','Скачать Modivi'):T('The first release is in progress','Готовим первый выпуск')}</h2>
 <p>${T('Windows 10 and 11 (64-bit). Linux and macOS builds are experimental.','Windows 10 и 11 (64 бита). Сборки для Linux и macOS экспериментальные.')}</p></div>
 <div class="endBtns">${byOs(release.version?exeLink(icon('save',19)+release.windows[0])+act('get',otherSystems(),'btn ghost'):builds,builds)}${versionLink()}</div></div></section>
 ${supportBlock()}
 <footer class="wrap"><div class="footbar"><a href="#top" aria-label="Modivi">${logo()}</a>
 ${act('docs',guides())}${gh()}${ext('../LICENSE','GPL-3.0-or-later')}
 ${act('credits',T('Licenses','Лицензии'))}${act('prefs',T('Display','Отображение'))}
 ${versionLink()}</div>
 <small>${T('Modivi by','Автор Modivi —')} ${ext('https://github.com/Reoptima','Reoptima')} · ${T('Free & open source','Бесплатно · Открытый код')}</small>
 <small>${T('Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.','Это неофициальный продукт Minecraft. Mojang и Microsoft его не одобряли и к нему отношения не имеют.')}</small></footer>`
}
function launchers(){
 return `<div class="launchers wrap"><span>${T('Works on Windows with','На Windows работает с')}</span>
 <div>${['Minecraft Launcher','Prism Launcher','Modrinth App','CurseForge App','ATLauncher'].map(s=>'<b>'+s+'</b>').join('')}</div></div>`
}
function docLink(id,text){return ext('guides/'+lang()+'-'+id+'.html',text+icon('out',17),'ref')}
function places(){
 return [
  [T('Village','Деревня'),T('Look inside a saved world','Загляни в свой мир'),T('Modivi manages Java Edition mods and opens saves in 3D. Pick a marker to explore without starting Minecraft.','Modivi управляет модами Java Edition и открывает миры в 3D. Выбери метку для просмотра без запуска Minecraft.'),'assets/village.webp','cube'],
  [T('Portal','Портал'),T('Plan a Nether portal','Рассчитай портал'),T('See where to build the other end. This is a placement preview. The world stays unchanged.','Узнай, где построить второй портал в Незере. Примерка не меняет мир.'),md+'portal.webp','gate'],
  [T('Chest','Сундук'),T('Look inside storage','Загляни в хранилище'),T('A height slice reveals the room. Check what was in a chest when the world was last saved.','На срезе по высоте видно комнату. Можно проверить, что лежало в сундуке при последнем сохранении.'),md+'inside.webp','chest'],
  [T('Trader','Торговец'),T('Check villager trades','Посмотри сделки'),T('This fisherman buys string for emeralds. Check what is available and which trades are still locked.','Этот рыбак покупает нити за изумруды. Посмотри доступные сделки и закрытые уровни.'),md+'trade.webp','gem']
 ]
}
function sprite(k){
 const paths={
 chest:['.kkkkkkkkkk.','kyyyyyyyyyyk','ktooooooooyk','ktooooooooyk','kttttttttttk','kkkkwwwwkkkk','kttkwsswkttk','kookssssko ok','kookkkkkkook','ktooooooootk','kttttttttttk','.kkkkkkkkkk.'],
 gate:['kkkkkkkkkk','kaaaakaakk','kakkkkkkak','kkvvvppvkk','kkvppvvvkk','kkpvvvvpkk','kavvvppvkk','kkvpvvvpkk','kkvvvpvvkk','kakkkkkkak','kkakaaakkk','kkkkkkkkkk'],
 gem:['...kkkk...','..kwgggk..','.kwggggdk.','kwggkkggdk','kwgkllkgdk','klgkllkgdk','klgkllkgdk','kdggllggdk','kddggggddk','.kddddddk.','..kkkkkk..']
 }[k]
 if(!paths)return icon('cube',26)
 const map={k:'#191827',w:'#fff6d2',s:'#a7b8c3',t:'#874529',y:'#ffdb69',o:'#ed972c',l:'#a2ff90',g:'#17da82',d:'#0d7655',a:'#413150',v:'#ae54ff',p:'#781ae2'}
 return '<svg class="sprite" viewBox="0 0 12 12" aria-hidden="true" shape-rendering="crispEdges">'+paths.map((r,y)=>r.replace(' ','').split('').map((v,x)=>v==='.'?'':'<rect x="'+(x+(12-r.trim().replace(' ','').length)/2)+'" y="'+y+'" width="1.04" height="1.04" fill="'+map[v]+'"/>').join('')).join('')+'</svg>'
}
// The published page comes with its content, marked with its language (publish.cjs). It is left in place: nothing blinks.
let rendered=false
function render(){
 document.documentElement.lang=lang()
 document.documentElement.id='top'
 document.body.classList.toggle('still',quiet())
 document.body.classList.toggle('contrast',bold)
 document.title=front[lang()].title
 $('meta[name=description]').content=front[lang()].text
 $('link[rel=canonical]').href='https://modivi.me/'+T('',front.ru.file)
 if(rendered||root.dataset.lang!==lang())root.innerHTML=header()+'<main id="main">'+revisedHome()+'</main>'+foot()+'<div class="toast" role="status"></div>'
 rendered=true
 delete document.documentElement.dataset.wait
 bindStory()
}
function announce(str,visible=false){
 let node=$('dialog[open] .toast')||$('.toast')
 node.classList.toggle('visible',visible)
 node.textContent=str
 clearTimeout(announce.timer)
 announce.timer=setTimeout(()=>{node.textContent='';node.classList.remove('visible')},3000)
}
const systemNames=()=>[T('Windows 10 or 11 · 64-bit','Windows 10 или 11 · 64 бита'),T('Linux · x86-64 · Experimental','Linux · x86-64 · Экспериментально'),T('macOS 11+ · Experimental','macOS 11+ · Экспериментально')]
const systemNotes=()=>[T('Modivi.exe runs without an installer. The current executable is unsigned. Supports Minecraft Launcher, Prism Launcher, Modrinth App, CurseForge App and ATLauncher.','Modivi.exe работает без установки. У файла пока нет цифровой подписи. Поддерживаются Minecraft Launcher, Prism Launcher, Modrinth App, CurseForge App и ATLauncher.'),T('The .tar.gz build needs OpenSSL 3 and X11 or Wayland. Check the installation guide before trying it.','Для сборки .tar.gz нужны OpenSSL 3 и X11 или Wayland. Сначала прочти инструкцию.'),T('For Apple silicon (M1 and later). The app is unsigned and has not been notarized by Apple.','Для Apple silicon (M1 и новее). У программы нет подписи Apple Developer ID и нотариального заверения Apple.')]
function os(){
 const labels=['Windows','Linux','macOS']
 return `<div class="tabs" role="group" aria-label="${T('Operating system','Система')}">${labels.map((o,i)=>act('os-'+i,o,'','aria-pressed="'+(system===i)+'"')).join('')}</div>
 <div class="osdesc"><b>${systemNames()[system]}</b>
 <p>${systemNotes()[system]}</p>
 <small>Fabric · Quilt · NeoForge · Forge</small></div>
 ${system?docLink('install',T('Platform notes','Об этих системах')):ext('../README'+T('','.ru')+'.md',T('Project README','README проекта')+icon('out',16),'ref')}`
}
const otherSystems=()=>T('Other systems','Другие системы')
const exeLink=(text,extra='')=>`<a class="btn primary download" href="${release.url+release.windows[0]}" ${extra}>${text}</a>`
function downloads(){
 const row=(file,name,note)=>`<a href="${release.url+file}"><span><b>${name}</b><em>${file}</em><small>${note}</small></span>${icon('save',20)}</a>`
 const setup=release.windows[1]?row(release.windows[0],systemNames()[0],T('The installer. It adds Modivi to the Start menu and needs no administrator rights. The current file is unsigned.','Установщик. Добавляет Modivi в меню «Пуск», права администратора не нужны. У файла пока нет цифровой подписи.')):''
 return `<div class="links files">${setup+release.files.map((file,i)=>row(file,systemNames()[i],systemNotes()[i])).join('')}</div>
 <div class="ways"><a class="ref" href="${release.url+release.sums}">${T('Checksums','Контрольные суммы')}</a>${docLink('install',T('Platform notes','Об этих системах'))}${ext(git+'/releases',T('All releases','Все выпуски')+icon('out',17),'ref')}</div>`
}
function credits(){
 return `<p>${T('World footage and stills','Мир на кадрах и в роликах')} · ${ext('https://mcmeddon.com/worlds/20240620-ikalyxa','ikalyxa')} — McMeddon · ${ext('https://creativecommons.org/licenses/by-nc/4.0/','CC BY-NC 4.0')} · ${ext('https://mcmeddon.com/terms',T('Creator’s terms','Условия автора'))}. ${T('Captured and cropped in Modivi. The Journey map is a separate example.','Снято в Modivi, кадры обрезаны. Карта Journey — отдельный пример.')}</p>
 <p>${T('Music','Музыка')} · ${ext('https://incompetech.com/music/royalty-free/index.html?Search=Search&isrc=USUAN1700010','Digital Lemonade')} — Kevin MacLeod (incompetech.com) · ${ext('https://creativecommons.org/licenses/by/4.0/','CC BY 4.0')}. ${T('Edited for length, volume and fades.','Трек сокращён, изменена громкость, добавлены переходы.')}</p><p>Golos Text · ${ext('assets/OFL.txt','SIL OFL 1.1')}</p>
 <small>NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.</small>`
}
function show(key){
 const isFilm=key==='trailer'||key==='world'
 const contents={
 menu:[T('Menu','Меню'),`<div class="links">${build()}${storyNav(true)}${versionLink()}${supportLink()}${act('docs',guides())}${act('prefs',T('Display settings','Настройки отображения'))}${act('trailer',T('Watch trailer','Смотреть ролик'))}${gh()}${act('credits',T('Licenses','Лицензии'))}</div>`],
 get:[T('Modivi for desktop','Modivi для компьютера'),release.version&&!handheld?downloads():`${release.version?'':`<p class="notice">${T('The first release hasn’t been published yet. Check GitHub Releases for availability.','Первый выпуск ещё не опубликован. Он появится в разделе Releases на GitHub.')}</p>`}
 <div id="os">${os()}</div><p class="mobilehint">${T('On a phone? Copy the release page link to open later on your computer.','С телефона можно скопировать ссылку на страницу выпусков и открыть её позже на компьютере.')}</p><div class="actions">${ext(git+'/releases',icon('github')+'GitHub Releases'+icon('out',15),'btn primary')}${act('copy',icon('copy',16)+T('Copy link for PC','Копировать для ПК'),'btn ghost')}</div>
 <div class="fallback" hidden><label>${T('Copy this link','Скопируй ссылку')}<input readonly value="${git}/releases"></label></div>`],
 docs:[guides(),`<p>${T('Guides open in a new tab. In Modivi, press ? for step-by-step help.','Инструкции откроются в отдельной вкладке. В программе нажми «?» для пошаговой справки.')}</p><div class="links">${[
 ['check',T('Checks before launch','Проверка перед запуском')],['my-mods',T('Mods, versions and updates','Моды, версии и обновления')],['worlds',T('Maps, 3D and trim','Карта, 3D и обрезка')],['game-and-mods',T('Settings, shaders and keys','Настройки, шейдеры и клавиши')],['together',T('Sharing and servers','Обмен сборками и серверы')],['history',T('Backups and restore','Копии и возврат')],['install',T('Installation and CLI','Установка и командная строка')]].map(([s,t])=>docLink(s,t)).join('')}
 ${versionLink()}${ext('guides/'+lang()+'.html',T('All documentation','Вся документация')+icon('out',17),'ref')}${gh()}</div>`],
 credits:[T('Media & font licenses','Лицензии на материалы'),credits()],
 prefs:[T('Display settings','Настройки отображения'),`<label class="toggle"><input type="checkbox" id="still" ${quiet()?'checked':''} ${motion.matches?'disabled':''}>${T('Reduce motion','Меньше движения')}</label>
 ${motion.matches?'<small>'+T('Enabled by your system','Включено в системе')+'</small>':''}
 <label class="toggle"><input type="checkbox" id="contrast" ${bold?'checked':''}>${T('High contrast','Высокий контраст')}</label>
 <p>${T('Use still previews and start recordings manually.','Вместо анимации появятся снимки. Записи можно воспроизвести вручную.')}</p>
 ${act('done',T('Done','Готово'),'btn primary')}`]
 }
 const [title,body]=isFilm?[key==='world'?T('Worlds in 3D','Миры в 3D'):T('Modivi trailer','Трейлер Modivi'),`<video playsinline controls preload="none" aria-label="Modivi"></video>${key==='trailer'?'<p>'+ext(tube,T('Watch on YouTube','Смотреть на YouTube')+icon('out',15))+'</p>':''}<details><summary>${T('Transcript & licenses','Текст и лицензии')}</summary><p lang="en">${transcripts[key].map(c=>c[2]).join(' ')}</p>${credits()}</details>`]:contents[key]
 dialog.className=key
 dialog.innerHTML=`<div class="dialoghead"><h2 id="modal-title">${title}</h2>${ico('done','cross',T('Close','Закрыть'))}</div>${body}<div class="toast" role="status"></div>`
 if(!dialog.open)dialog.showModal()
 chooseScene()
 dialog.scrollTop=0
 $('dialog .ic').focus({preventScroll:true})
 if(isFilm){
  let video=$('dialog video')
  video.src=md+key+'.mp4'
  let cc=video.addTextTrack('captions','English','en')
  cc.mode='hidden'
  transcripts[key].forEach(([s,e,c])=>cc.addCue(new VTTCue(s,e,c)))
  video.play().catch(()=>{})
 }
}
// The address of the page in this language: copied from the browser, it shows the preview in this language too.
// A page opened from a disk may not take another's address, so there `lang` keeps the choice.
function address(){
 const disk=url.protocol==='file:'
 if(!disk)url.pathname=url.pathname.replace(/[^/]*$/,T('',front.ru.file))
 for(let [k,v] of Object.entries({lang:disk&&lang(),still:calm&&1,contrast:bold&&1}))v?url.searchParams.set(k,v):url.searchParams.delete(k)
 url.hash=location.hash
 try{history.replaceState(null,'',url)}catch{}
}
function setOpts(){
 address()
 const y=scrollY
 render()
 window.scrollTo({top:y,behavior:'instant'})
}
async function copy(){
 const value=git+(dialog.open?'/releases':'')
 try{
  await navigator.clipboard.writeText(value)
  announce(T('Link copied','Ссылка скопирована'),true)
 }catch{
  if(!dialog.open)show('get')
  $('.fallback').hidden=false
  $('.fallback input').value=value
  $('.fallback input').select()
 }
}
function replaceDemo(id,content,focus,message){
 const panel=$(id)
 panel.innerHTML=content
 panel.querySelector(focus)?.focus({preventScroll:true})
 announce(message)
}
dialog.addEventListener('close',()=>{dialog.innerHTML='';chooseScene()})
dialog.addEventListener('click',e=>{
 let r=dialog.getBoundingClientRect()
 if(e.target===dialog&&(e.clientX<r.left||e.clientX>r.right||e.clientY<r.top||e.clientY>r.bottom))dialog.close()
})
document.addEventListener('change',e=>{
 const el=e.target
 if(el.id==='still'||el.id==='contrast'){
  if(el.id==='still')calm=el.checked
  else bold=el.checked
  setOpts()
 }
})
document.addEventListener('click',e=>{
 let b=e.target.closest('[data-do]')
 if(!b)return
 let k=b.dataset.do
 const n=Number(k.split('-')[1])
 if(homeAction(k,n))return
 if(k==='lang'){ru=!ru;setOpts();$('.locale').focus({preventScroll:true})}
 else if(k==='done')dialog.close()
 else if(k==='copy')copy()
 else if(k.startsWith('os-'))replaceDemo('#os',osSet(n),'[aria-pressed=true]',$('#os button[data-do="'+k+'"]').textContent)
 else show(k)
})
function osSet(n){system=n;return os()}
motion.addEventListener('change',()=>{render();if(dialog.open&&dialog.className==='prefs')show('prefs')})
if(url.searchParams.has('lang'))address() // An older link: /?lang=ru.
render()
if(location.hash)requestAnimationFrame(()=>document.getElementById(location.hash.slice(1))?.scrollIntoView())
