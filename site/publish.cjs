// SPDX-License-Identifier: GPL-3.0-or-later
// Builds _site/, the folder GitHub Pages serves at https://modivi.me/: the pages with everything they use, and the
// pictures from docs/ and news/ beside them. No dependencies: node site/publish.cjs
// Every link, picture and button is followed; the first one that leads nowhere stops the build.
const fs=require('node:fs'),path=require('node:path'),vm=require('node:vm')
const release=require('./release.js')
const front=require('./front.js')
const home='https://modivi.me/',code='https://github.com/Reoptima/modivi/blob/main/'
const repo=path.resolve(__dirname,'..'),out=path.join(repo,'_site')
const pages=['index.html','ru.html','404.html','updates-en.html','updates-ru.html',
 ...fs.readdirSync(path.join(__dirname,'guides')).map(name=>'guides/'+name)]
const written=new Map(),anchors=[]

// In the repository a page reaches docs/ and news/ one folder above the site; here they lie beside the pages.
// The other files of the project (README, LICENSE, the Markdown guides) are read on GitHub.
function rewrite(text,file){
 const depth=file.split('/').length-1
 return text.replace(/(["'`(])((?:\.\.\/)+)([\w./-]*)/g,(all,quote,ups,rest)=>{
  if(ups.length/3<=depth)return all
  if(ups.length/3>depth+1)throw Error(`${file}: ${ups+rest} is outside the repository`)
  return quote+(/^(docs|news)\//.test(rest)&&!rest.endsWith('.md')?'../'.repeat(depth):code)+rest
 }).replace(/(href=")((?:\.\.\/)*)index\.html(?=[?#"])/g,(all,href,ups)=>href+(ups||'./'))
}

// What a piece of markup or CSS refers to. Only a link the visitor presses may lead to another site.
function references(text,file){
 const found=[]
 for(const [,tag,attributes] of text.matchAll(/<(\w+)((?:\s+[\w:-]+(?:="[^"]*")?)*)\s*\/?>/g)){
  for(const [,name,value] of attributes.matchAll(/([\w:-]+)="([^"]*)"/g)){
   const ref=name==='data-file'?'assets/'+value+'.mp4':value
   if(!['href','src','srcset','poster','data-file'].includes(name)&&!(tag==='meta'&&value.startsWith(home)))continue
   if(/^(https?:)?\/\//.test(ref)&&!ref.startsWith(home)){
    if(tag!=='a')throw Error(`${file}: ${ref} is loaded from another site`)
    if(ref.startsWith(code)&&!fs.existsSync(path.join(repo,ref.slice(code.length))))throw Error(`${file}: ${ref} is not in the repository`)
   }else found.push(ref)
  }
 }
 for(const [,ref] of text.matchAll(/url\(["']?([^"')]+)["']?\)/g))found.push(ref)
 return found
}

// Copies the file a reference leads to, with all that file needs, and returns its path in _site.
function follow(ref,file){
 const [address,anchor]=ref.split('#')
 const local=address.startsWith(home)?'/'+address.slice(home.length):address
 const plain=decodeURIComponent(local.split('?')[0])
 const from=plain.startsWith('/')||file==='404.html'?'':path.posix.dirname(file)
 let target=path.posix.normalize(path.posix.join(from,plain.replace(/^\//,'')||(local?'.':path.posix.basename(file))))
 if(target==='.'||target.endsWith('/'))target=path.posix.join(target,'index.html')
 if(target.startsWith('..'))throw Error(`${file}: ${ref} is outside the site`)
 if(anchor)anchors.push([file,ref,target,decodeURIComponent(anchor)])
 if(written.has(target))return
 const source=path.join(/^(docs|news)\//.test(target)?repo:__dirname,target)
 if(!fs.existsSync(source)||!fs.statSync(source).isFile())throw Error(`${file}: ${ref} is not found`)
 fs.mkdirSync(path.dirname(path.join(out,target)),{recursive:true})
 if(!/\.(html|css|js)$/.test(target)){
  written.set(target,'')
  fs.copyFileSync(source,path.join(out,target))
  return
 }
 let text=rewrite(fs.readFileSync(source,'utf8').replaceAll('\r\n','\n'),target)
 // GitHub shows this page at any address, however deep.
 if(target==='404.html')text=text.replace('<head>','<head>\n<base href="/">')
 written.set(target,text)
 fs.writeFileSync(path.join(out,target),text)
 if(!target.endsWith('.js'))for(const next of references(text,target))follow(next,target)
}

// The home page is drawn by its scripts. Run them on a stand-in document, press every button and return the markup:
// the page itself first, then what the buttons show.
function draw(lang,file,search=''){
 const markup=[],listeners=[],pressed=new Set(['lang'])
 const node=new Proxy(function(){},{
  get:(_,key)=>key===Symbol.toPrimitive?()=>'':key===Symbol.iterator?()=>[].values():node,
  set:(_,key,value)=>{
   if(key==='innerHTML')markup.push(value)
   if(key==='src')markup.push(`<video src="${value}">`)
   return true
  },
  apply:()=>node,construct:()=>node
 })
 const document={hidden:true,documentElement:{lang:written.get(file).match(/<html lang="(\w+)">/)[1],classList:node,dataset:{}},body:node,head:node,querySelector:()=>node,getElementById:()=>node,
  createElement:()=>node,addEventListener:(type,listener)=>{if(type==='click')listeners.push(listener)}}
 const page={document,URL,location:{href:home+(file==='index.html'?'':file)+search,hash:''},navigator:{clipboard:node},
  matchMedia:()=>node,history:{replaceState:(state,title,url)=>{address=String(url)}},IntersectionObserver:node,VTTCue:node,scrollY:0,innerHeight:800,
  addEventListener(){},scrollTo(){},requestAnimationFrame(){},setTimeout(){},clearTimeout(){}}
 let address=home+(file==='index.html'?'':file)
 page.window=page
 vm.createContext(page)
 for(const [,script] of written.get(file).matchAll(/<script defer src="([^"]+)"/g))vm.runInContext(written.get(script),page,{filename:script})
 if(!markup[0].includes(`href="guides/${lang}-`)||address!==home+(lang==='en'?'':front[lang].file))throw Error(`${file}${search}: not the page in “${lang}”`)
 for(let i=0;i<markup.length;i++){
  for(const [,key] of markup[i].matchAll(/data-do="([^"]+)"/g)){
   if(pressed.has(key))continue
   pressed.add(key)
   const target={closest:selector=>selector==='[data-do]'?{dataset:{do:key}}:null}
   for(const listener of listeners)listener({target})
  }
 }
 return markup
}

fs.rmSync(out,{recursive:true,force:true})
for(const page of pages)follow('/'+page,page)
const drawnHome={en:draw('en','index.html'),ru:draw('ru',front.ru.file)},drawn=[...drawnHome.en,...drawnHome.ru].join('\n')
// The links given out before the Russian page had its own address.
for(const lang of ['en','ru'])draw(lang,'index.html','?lang='+lang)
for(const ref of references(drawn,'index.html'))follow(ref,'index.html')
for(const [file,ref,target,anchor] of anchors){
 const text=target==='index.html'||target===front.ru.file?drawn+' id="top"':written.get(target)
 if(!text.includes(`id="${anchor}"`))throw Error(`${file}: ${ref} has no such place`)
}
for(const [lang,{file,title}] of Object.entries(front)){
 const text=written.get(file)
 if(!text.includes(`<html lang="${lang}">`)||!text.includes(`<meta property="og:title" content="${title}">`))throw Error(`${file}: run node site/build-pages.cjs after changing front.js or index.html`)
 if(text.split('<link rel="icon"')[1]!==written.get('index.html').split('<link rel="icon"')[1])throw Error(`${file}: run node site/build-pages.cjs after changing index.html`)
}
// The home page's content goes into the page: a robot or a visitor without scripts reads it, and the scripts find it in
// place. It is only here, not in the repository.
for(const [lang,{file}] of Object.entries(front)){
 const empty='<div id="root"></div>',page=drawnHome[lang][0],text=written.get(file)
 if(text.split(empty).length!==2)throw Error(`${file}: no place for the content`)
 if(page.split('<h1>').length!==2||!page.includes(`href="guides/${lang}-worlds.html"`))throw Error(`${file}: the content is not the home page`)
 written.set(file,text.replace(empty,()=>`<div id="root" data-lang="${lang}">${page}</div>`))
 fs.writeFileSync(path.join(out,file),written.get(file))
}
const addresses=[home]
for(const page of pages.filter(name=>name!=='index.html'&&name!=='404.html')){
 const address=home+page
 if(!written.get(page).includes(`<link rel="canonical" href="${address}">`))throw Error(`${page}: the canonical address is not ${address}`)
 if(page.startsWith('updates-')&&!written.get(page).includes(`data-release="${release.version}"`))throw Error(`${page}: run node site/build-pages.cjs after changing release.js`)
 addresses.push(address)
}
fs.writeFileSync(path.join(out,'robots.txt'),`User-agent: *\nAllow: /\n\nSitemap: ${home}sitemap.xml\n`)
fs.writeFileSync(path.join(out,'sitemap.xml'),`<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${addresses.map(address=>` <url><loc>${address}</loc></url>`).join('\n')}
</urlset>
`)
const size=[...written.keys()].reduce((sum,file)=>sum+fs.statSync(path.join(out,file)).size,0)
console.log(`_site: ${pages.length} pages, ${written.size+2} files, ${(size/1e6).toFixed(1)} MB. Release: ${release.version||'not published'}.`)
