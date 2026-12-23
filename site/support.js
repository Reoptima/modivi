// SPDX-License-Identifier: GPL-3.0-or-later
const kofiURL='https://ko-fi.com/reoptima'
function badgeIcon(star=false){
 const rows=star?['.....#.....','....###....','....###....','###########','.#########.','..#######..','..#######..','..###.###..','.##.....##.','.#.......#.']:['.###...###.','#####.#####','###########','###########','###########','.#########.','..#######..','...#####...','....###....','.....#.....']
 const colors=star?['#fff3ac','#ffcf51','#ec8d35']:['#ffa4ae','#ff636e','#ce354d']
 return '<svg aria-hidden="true" class="supIcon" viewBox="0 0 11 10" shape-rendering="crispEdges">'+rows.map((s,y)=>[...s].map((c,x)=>c==='#'?'<rect width="1" height="1" x="'+x+'" y="'+y+'" fill="'+colors[y<2?0:y>6?2:1]+'"/>':'').join('')).join('')+'</svg>'
}

function supportLink(){return anchor('support',badgeIcon()+T('Support','Поддержать'),'heartLink')}
function versionLink(){return '<a class="versionLink" href="updates-'+lang()+'.html">'+T('What’s new','Что нового')+'</a>'}
function supportBlock(){
 return `<section id="support" class="wrap supp">
 <div class="supIntro">
 <h2>${badgeIcon()}${T('Support Modivi','Поддержать Modivi')}</h2>
 <p>${T('A GitHub star or a link sent to a friend helps more players find Modivi.','Звезда на GitHub или ссылка в чате помогут другим игрокам найти Modivi.')}</p>
 <div class="supActions">${ext(git,badgeIcon(true)+T('Star on GitHub','Звезда на GitHub')+icon('out',15),'btn ghost')}${act('copy',icon('copy',16)+T('Copy project link','Скопировать ссылку'),'btn ghost')}</div>
 <div class="ways">${ext(git+'/issues/new?template=idea.yml',T('Suggest an idea','Предложить идею')+icon('out',15),'ref')} ${ext('../CONTRIBUTING.md',T('Help translate','Помочь с переводом')+icon('out',15),'ref')}</div>
 </div>
 <div class="supCreator"><b>${T('Support development','Поддержать разработку')}</b>
 <p>${T('All features are free. Support is optional.','Все функции бесплатны. Поддержка по желанию.')}</p>
 <div class="supportChoices">${ext(kofiURL,'<img width="218" height="34" src="../docs/readme/ko-fi.png" alt="'+T('Support Modivi on Ko-fi','Поддержать Modivi на Ko-fi')+'">','koButton')}
 ${ext('https://www.patreon.com/c/Reoptima','<img width="120" height="34" src="../docs/readme/patreon.svg" alt="'+T('Support Modivi on Patreon','Поддержать Modivi на Patreon')+'">','koButton')}</div></div>
 </section>`
}
