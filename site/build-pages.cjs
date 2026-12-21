// Offline snapshots of the original local documentation. No runtime dependency.
const fs=require('node:fs'),path=require('node:path')
const {marked}=require('marked')
process.chdir(__dirname)
const base='../docs/'
fs.mkdirSync('guides',{recursive:true})
const pages=['check','my-mods','worlds','history','game-and-mods','together','find','pick-mods','crashes','search','accessibility','modivi','performance','install']
function html(lang,title,body,twin,orig=''){
 const t=(en,ru)=>lang==='ru'?ru:en
 return `<!DOCTYPE html><html lang="${lang}"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><meta name="robots" content="noindex"><title>${title} · Modivi</title><link rel="icon" href="../assets/m.svg"><link rel="stylesheet" href="../base.css"><link rel="stylesheet" href="../guide.css"><body><header><a href="${lang}.html"><img width="32" alt="" src="../assets/m.svg"> Modivi · ${t('Guides','Справка')}</a><a href="${twin}.html">${t('Русский','English')}</a></header><main>${body}</main><footer><a href="${lang}.html">${t('All guides','Все разделы')}</a> · <a href="../index.html?lang=${lang}">${t('Modivi home','На главную')}</a> · <a href="https://github.com/Reoptima/modivi">GitHub</a>${orig?' · <a href="'+orig+'">Markdown</a>':''}</footer></body></html>`
}
for(const lang of ['ru','en']){
 const other=lang==='ru'?'en':'ru',title=lang==='ru'?'Справка по Modivi':'Modivi guides'
 let index='<h1>'+title+'</h1><div class="list">'
 for(let page of pages){
  const file=base+lang+'/'+page+'.md',text=fs.readFileSync(file,'utf8').replace(/\r/g,'')
  const h=text.match(/^# (.+)$/m)[1]
  const body=marked.parse(text.slice(text.indexOf('# '+h)))
   .replaceAll('src="../screenshots/','loading="lazy" src="../../docs/screenshots/')
   .replaceAll('srcset="../screenshots/','srcset="../../docs/screenshots/')
   .replaceAll('.gif"','.webp"')
   .replaceAll('href="worlds.md"','href="'+lang+'-worlds.html"')
   .replaceAll('href="../../../../issues"','href="https://github.com/Reoptima/modivi/issues"')
  if(/<(?:script|iframe|video)|src="http| on\w+=/i.test(body))throw Error('Unexpected markup '+file)
  for(const [,ref] of body.matchAll(/(?:href|src|srcset)="([^"]+)"/g)){
   if(ref.startsWith('https:')||ref.startsWith('http:')||ref.endsWith('.html'))continue
   if(!fs.existsSync(path.resolve('guides',ref))) throw Error(ref)
  }
  fs.writeFileSync('guides/'+lang+'-'+page+'.html',html(lang,h,body,other+'-'+page,'../'+file))
  index+='<a href="'+lang+'-'+page+'.html">'+h+'</a>'
 }
 fs.writeFileSync('guides/'+lang+'.html',html(lang,title,index+'</div>',other))
}

// The in-app articles use a cover, headings, short paragraphs and groups of pictures.
// Keep each version offline and make every caption available without JavaScript.
const versions=fs.readdirSync('../news',{withFileTypes:true})
 .filter(d=>d.isDirectory()&&/^\d+\.\d+\.\d+$/.test(d.name)).map(d=>d.name)
 .sort((a,b)=>b.localeCompare(a,'en',{numeric:true}))
const draft=new Set(['0.1.0'])
const esc=s=>s.replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;')
for(const lang of ['en','ru']){
 const t=(en,ru)=>lang==='ru'?ru:en
 const title=t('What’s new in Modivi','Что нового в Modivi')
 const toc=[],stories=[]
 for(const version of versions){
  const folder='../news/'+version+'/'
  const slug='v'+version.replaceAll('.','-')
  const text=fs.readFileSync(folder+lang+'.md','utf8').replaceAll('\r','').trim()
  const [cover,head,...parts]=text.split(/\n\s*\n/)
  if(!cover.startsWith('![](cover.webp)')||!head.startsWith('# '))throw Error(folder)
  const status=draft.has(version)?t('In development','Готовится'):t('Released','Выпущено')
  toc.push('<a href="#'+slug+'">'+version+' · '+status+'</a>')
  let story=`<article id="${slug}"><img class="cover" src="${folder}cover.webp" alt="Modivi"><div class="status">${version} · ${status}</div>
<h2>${esc(head.slice(2))}</h2>`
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
   }else story+=marked.parse(part)
  }
  stories.push(story+'</article>')
 }
 const other=t('ru','en')
 const body=`<!DOCTYPE html>
<html lang="${lang}">
<head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="robots" content="noindex"><title>${title}</title>
<link rel="icon" href="assets/m.svg"><link rel="stylesheet" href="base.css"><link rel="stylesheet" href="updates.css"></head>
<body>
<header><a href="index.html?lang=${lang}"><img src="assets/m.svg" width="34" alt="">Modivi</a>
<nav><a href="guides/${lang}.html">${t('Guides','Справка')}</a><a href="updates-${other}.html" lang="${other}">${t('Русский','English')}</a></nav></header>
<main><h1>${title}</h1>${toc.length>1?'<nav class="versions">'+toc.join('')+'</nav>':''}
${stories.join('\n')}
<div class="more"><a class="btn primary" href="index.html?lang=${lang}#support">${t('Support Modivi','Поддержать Modivi')}</a>
<a class="btn ghost" href="https://github.com/Reoptima/modivi/releases">GitHub Releases</a></div></main>
<footer><a href="index.html?lang=${lang}">${t('Back to Modivi','На главную')}</a> · Reoptima · GPL-3.0-or-later</footer>
</body></html>`
 fs.writeFileSync('updates-'+lang+'.html',body+'\n')
}
