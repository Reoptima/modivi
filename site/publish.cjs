// SPDX-License-Identifier: GPL-3.0-or-later
// Builds _site/, the folder GitHub Pages serves at https://modivi.me/: the pages with everything they use, and the
// pictures from docs/ and news/ beside them. No dependencies: node site/publish.cjs
// Every link, picture and button is followed; the first one that leads nowhere stops the build.
const fs=require('node:fs'),path=require('node:path'),vm=require('node:vm')
const release=require('./release.js')
const home='https://modivi.me/',code='https://github.com/Reoptima/modivi/blob/main/'
const repo=path.resolve(__dirname,'..'),out=path.join(repo,'_site')
const pages=['index.html','404.html','updates-en.html','updates-ru.html',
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

// The home page is drawn by its scripts. Run them on a stand-in document, press every button and return the markup.
function draw(lang){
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
 const document={hidden:true,documentElement:node,body:node,head:node,querySelector:()=>node,getElementById:()=>node,
  createElement:()=>node,addEventListener:(type,listener)=>{if(type==='click')listeners.push(listener)}}
 const page={document,URL,location:{href:home+'?lang='+lang,hash:''},navigator:{userAgent:'',platform:'Win32',clipboard:node},
  matchMedia:()=>node,history:node,IntersectionObserver:node,VTTCue:node,scrollY:0,innerHeight:800,
  addEventListener(){},scrollTo(){},requestAnimationFrame(){},setTimeout(){},clearTimeout(){}}
 page.window=page
 vm.createContext(page)
 for(const [,file] of written.get('index.html').matchAll(/<script defer src="([^"]+)"/g))vm.runInContext(written.get(file),page,{filename:file})
 for(let i=0;i<markup.length;i++){
  for(const [,key] of markup[i].matchAll(/data-do="([^"]+)"/g)){
   if(pressed.has(key))continue
   pressed.add(key)
   const target={closest:selector=>selector==='[data-do]'?{dataset:{do:key}}:null}
   for(const listener of listeners)listener({target})
  }
 }
 return markup.join('\n')
}

fs.rmSync(out,{recursive:true,force:true})
for(const page of pages)follow('/'+page,page)
const drawn=['en','ru'].map(draw).join('\n')
for(const ref of references(drawn,'index.html'))follow(ref,'index.html')
for(const [file,ref,target,anchor] of anchors){
 const text=target==='index.html'?drawn+' id="top"':written.get(target)
 if(!text.includes(`id="${anchor}"`))throw Error(`${file}: ${ref} has no such place`)
}
const addresses=[home,home+'?lang=ru']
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
