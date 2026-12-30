// Offline snapshots of the original local documentation. No runtime dependency.
const fs=require('node:fs'),path=require('node:path')
const {marked}=require('marked')
const release=require('./release.js')
const front=require('./front.js')
process.chdir(__dirname)
const esc=s=>s.replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;')
// The first words of a page, whole sentences where they fit: search results and link previews show them.
function summary(body){
 const words=body.replace(/<(h\d|pre|picture)[^>]*>.*?<\/\1>/gs,' ').replace(/<\/?(a|code|em|strong)\b[^>]*>/g,'').replace(/<[^>]+>/g,' ').replace(/\s+/g,' ').trim()
 if(words.length<=200)return words.replaceAll('"','&quot;')
 const start=words.slice(0,200),end=Math.max(...['. ','? ','! '].map(s=>start.lastIndexOf(s)))
 return (end>80?start.slice(0,end+1).replace(/(?<=[.?!]) \S+\.$/,''):start.slice(0,start.lastIndexOf(' ')).replace(/[\s,;:—-]+$/,'')+'…').replaceAll('"','&quot;')
}
// Description, address and link preview. `pages` holds the page's address in each language.
function head(lang,title,text,pages){
 const url='https://modivi.me/',ru=lang==='ru'
 return `<meta name="description" content="${text}">
<link rel="canonical" href="${url+pages[lang]}">
<link rel="alternate" hreflang="en" href="${url+pages.en}">
<link rel="alternate" hreflang="ru" href="${url+pages.ru}">
<meta property="og:type" content="website">
<meta property="og:site_name" content="Modivi">
<meta property="og:title" content="${esc(title)}">
<meta property="og:description" content="${text}">
<meta property="og:url" content="${url+pages[lang]}">
<meta property="og:locale" content="${ru?'ru_RU':'en_US'}">
<meta property="og:locale:alternate" content="${ru?'en_US':'ru_RU'}">
<meta property="og:image" content="${url}assets/${ru?'og-ru':'og'}.jpg">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="${ru?'Modivi — менеджер модов и миров для Minecraft: Java Edition':'Modivi, a mod and world manager for Minecraft: Java Edition'}">
<meta name="twitter:card" content="summary_large_image">
`
}
// The home page: index.html is written by hand, but for the lines about the page itself, and the Russian one is its copy.
// The scripts draw the rest in the language of the page.
{
 const about=/<title>.*(?=<link rel="icon")/s,home=fs.readFileSync('index.html','utf8').replace(/\r/g,'')
 if(!about.test(home))throw Error('index.html: no lines from <title> to the icon')
 for(const [lang,{file,title,text}] of Object.entries(front)){
  const lines=`<title>${title}</title>\n${head(lang,title,text,{en:'',ru:front.ru.file})}<link rel="alternate" hreflang="x-default" href="https://modivi.me/">\n`
  fs.writeFileSync(file,home.replace(about,()=>lines).replace(/<html lang="\w+">/,`<html lang="${lang}">`))
 }
}
const base='../docs/'
fs.mkdirSync('guides',{recursive:true})
const pages=['check','my-mods','worlds','history','game-and-mods','together','ai-apps','find','pick-mods','crashes','search','accessibility','modivi','performance','install']
function html(lang,title,body,text,page,orig=''){
 const pages={en:'guides/en'+page+'.html',ru:'guides/ru'+page+'.html'},twin=(lang==='ru'?'en':'ru')+page
 const t=(en,ru)=>lang==='ru'?ru:en
 return `<!DOCTYPE html><html lang="${lang}"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>${title} · Modivi</title>
${head(lang,title+' · Modivi',text,pages)}<link rel="icon" type="image/png" sizes="180x180" href="../assets/icon.png"><link rel="apple-touch-icon" href="../assets/icon.png"><link rel="stylesheet" href="../base.css"><link rel="stylesheet" href="../guide.css"><body><header><a href="${lang}.html"><img width="32" alt="" src="../assets/m.svg"> Modivi · ${t('Guides','Справка')}</a><a href="${twin}.html">${t('Русский','English')}</a></header><main>${body}</main><footer><a href="${lang}.html">${t('All guides','Все разделы')}</a> · <a href="../${front[lang].file}">${t('Modivi home','На главную')}</a> · <a href="https://github.com/Reoptima/modivi">GitHub</a>${orig?' · <a href="'+orig+'">Markdown</a>':''}</footer></body></html>`
}
for(const lang of ['ru','en']){
 const title=lang==='ru'?'Справка по Modivi':'Modivi guides',names=[]
 let index='<h1>'+title+'</h1><div class="list">'
 for(let page of pages){
  const file=base+lang+'/'+page+'.md',text=fs.readFileSync(file,'utf8').replace(/\r/g,'')
  const h=text.match(/^# (.+)$/m)[1]
  const body=marked.parse(text.slice(text.indexOf('# '+h)))
   // The headings are named as GitHub names them, so a link to a part of the page works here too.
   .replace(/<(h[23])>(.*?)<\/\1>/g,(all,tag,text)=>`<${tag} id="${text.replace(/<[^>]+>|&[^;]+;/g,'').toLowerCase().replace(/[^\p{L}\p{N} _-]/gu,'').replaceAll(' ','-')}">${text}</${tag}>`)
   .replaceAll('src="../screenshots/','loading="lazy" src="../../docs/screenshots/')
   .replaceAll('srcset="../screenshots/','srcset="../../docs/screenshots/')
   .replaceAll('.gif"','.webp"')
   .replace(/href="([a-z-]+)\.md(#[^"]*)?"/g,(all,to,part='')=>pages.includes(to)?`href="${lang}-${to}.html${part}"`:all)
   .replaceAll('href="../../../../issues"','href="https://github.com/Reoptima/modivi/issues"')
  if(/<(?:script|iframe|video)|src="http| on\w+=/i.test(body))throw Error('Unexpected markup '+file)
  for(const [,ref] of body.matchAll(/(?:href|src|srcset)="([^"]+)"/g)){
   if(ref.startsWith('#')||ref.startsWith('https:')||ref.startsWith('http:')||/\.html(#|$)/.test(ref))continue
   if(!fs.existsSync(path.resolve('guides',ref))) throw Error(ref)
  }
  fs.writeFileSync('guides/'+lang+'-'+page+'.html',html(lang,h,body,summary(body),'-'+page,'../'+file))
  names.push(h)
  index+='<a href="'+lang+'-'+page+'.html">'+h+'</a>'
 }
 fs.writeFileSync('guides/'+lang+'.html',html(lang,title,index+'</div>',summary(names.join('. ')),''))
}
// A link to a part of another page: the part is there.
for(const file of fs.readdirSync('guides'))for(const [,to,part] of fs.readFileSync('guides/'+file,'utf8').matchAll(/href="([\w-]+\.html)#([^"]+)"/g)){
 if(!fs.readFileSync('guides/'+to,'utf8').includes(`id="${decodeURIComponent(part)}"`))throw Error(file+': '+to+'#'+decodeURIComponent(part))
}

// The in-app articles use a cover, headings, short paragraphs and groups of pictures.
// Keep each version offline and make every caption available without JavaScript.
const versions=fs.readdirSync('../news',{withFileTypes:true})
 .filter(d=>d.isDirectory()&&/^\d+\.\d+\.\d+$/.test(d.name)).map(d=>d.name)
 .sort((a,b)=>b.localeCompare(a,'en',{numeric:true}))
if(release.version&&!versions.includes(release.version))throw Error('release.js: no news for '+release.version)
const draft=version=>version.localeCompare(release.version||'0','en',{numeric:true})>0
for(const lang of ['en','ru']){
 const t=(en,ru)=>lang==='ru'?ru:en
 const title=t('What’s new in Modivi','Что нового в Modivi')
 const toc=[],stories=[]
 let text=''
 for(const version of versions){
  const folder='../news/'+version+'/'
  const slug='v'+version.replaceAll('.','-')
  const source=fs.readFileSync(folder+lang+'.md','utf8').replaceAll('\r','').trim()
  const [cover,heading,...parts]=source.split(/\n\s*\n/)
  if(!cover.startsWith('![](cover.webp)')||!heading.startsWith('# '))throw Error(folder)
  const status=draft(version)?t('In development','Готовится'):t('Released','Выпущено')
  toc.push('<a href="#'+slug+'">'+version+' · '+status+'</a>')
  let story=`<article id="${slug}"><img class="cover" src="${folder}cover.webp" alt="Modivi"><div class="status">${version} · ${status}</div>
<h2>${esc(heading.slice(2))}</h2>`
  let gallery=0
  for(const part of parts){
   if(part.startsWith('## ')){
    story+='<h3>'+esc(part.slice(3))+'</h3>'
   }else if(part.startsWith('![')){
    const pictures=part.split('\n').map(line=>{
     const match=line.match(/^!\[([^\]]+)\]\(([\w.-]+\.webp)\)$/)
     if(!match||!fs.existsSync(folder+match[2]))throw Error(line)
     const alt=esc(match[1]),url=folder+match[2]
     return `<figure><a href="${url}" target="_blank" rel="noopener"><img loading="lazy" src="${url}" alt="${alt}"></a><figcaption>${alt}</figcaption></figure>`
    })
    story+='<div class="gallery" data-n="'+(++gallery)+'">'+pictures.join('')+'</div>'
   }else{
    const words=marked.parse(part)
    text||=summary(words)
    story+=words
   }
  }
  stories.push(story+'</article>')
 }
 const other=t('ru','en')
 const body=`<!DOCTYPE html>
<html lang="${lang}">
<head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>${title}</title>
${head(lang,title,text,{en:'updates-en.html',ru:'updates-ru.html'})}<link rel="icon" type="image/png" sizes="180x180" href="assets/icon.png"><link rel="apple-touch-icon" href="assets/icon.png"><link rel="stylesheet" href="base.css"><link rel="stylesheet" href="updates.css"></head>
<body>
<header><a href="${front[lang].file}"><img src="assets/m.svg" width="34" alt="">Modivi</a>
<nav><a href="guides/${lang}.html">${t('Guides','Справка')}</a><a href="updates-${other}.html" lang="${other}">${t('Русский','English')}</a></nav></header>
<main data-release="${release.version}"><h1>${title}</h1>${toc.length>1?'<nav class="versions">'+toc.join('')+'</nav>':''}
${stories.join('\n')}
<div class="more"><a class="btn primary" href="${front[lang].file}#support">${t('Support Modivi','Поддержать Modivi')}</a>
<a class="btn ghost" href="https://github.com/Reoptima/modivi/releases">GitHub Releases</a></div></main>
<footer><a href="${front[lang].file}">${t('Back to Modivi','На главную')}</a> · Reoptima · GPL-3.0-or-later</footer>
</body></html>`
 fs.writeFileSync('updates-'+lang+'.html',body+'\n')
}
