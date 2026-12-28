// SPDX-License-Identifier: GPL-3.0-or-later
// Same 5x7 lettering and row colours as the Modivi trailer.
function logo(dark=false){
 const bits=['17,27,21,21,17,17,17','0,0,14,17,17,17,14','1,1,15,17,17,17,15','1,0,1,1,1,1,1','0,0,17,17,17,10,4','1,0,1,1,1,1,1']
 const tones=dark?['#228458','#1b774f','#166644','#155c40','#13533a','#114834','#0b382c']:['#95ec80','#81e17b','#69d878','#51cd6f','#3abb66','#2aaf5e','#1ca55b']
 let left=0,path=''
 bits.forEach((b,i)=>{
  let w=[3,5].includes(i)?1:5
  b.split(',').forEach((row,j)=>{for(let k=0;k<w;k++)if(row & 1<<(w-k-1))path+='<rect x="'+(left+k)+'" y="'+j+'" width="1.01" height="1.01" fill="'+tones[j]+'"/>'})
  left+=w+1
 })
 return '<svg viewBox="0 0 27 7" class="logo" role="img" aria-label="Modivi" shape-rendering="crispEdges">'+path+'</svg>'
}
const paths={
 play:'M7 4.5v15l13-7.5Z',next:'M4 12h16m-6-6 6 6-6 6',back:'M20 12H4m6-6-6 6 6 6',out:'M6 18 18 6M6 6h12v12',
 cross:'M6 6l12 12M6 18 18 6',ok:'M4 12l5 5 11-11',plus:'M4 12h16M12 4v16',minus:'M4 12h16',down:'m6 9 6 6 6-6',
 globe:'M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0M2 12h20M12 2a15 15 0 0 1 0 20 15 15 0 0 1 0-20',
 prefs:'M3 7h3m4 0h11M3 17h11m4 0h3M6 5h4v4H6zM14 15h4v4h-4z',
 book:'M12 6Q7 3 2 5v14q5-2 10 1 5-3 10-1V5q-5-2-10 1v14',
 grid:'M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z',
 cube:'m12 2 9 5v10l-9 5-9-5V7zM3 7l9 5 9-5M12 12v10m-4-17 8 4.5',
 history:'M3 4v6h6M3 10a9 9 0 1 1 2 8M12 7v5l3 2',
 undo:'M3 10h11a5 5 0 0 1 0 10h-4M8 5l-5 5 5 5',
 warn:'M12 3 2 20h20zM12 9v4m0 3v.5',
 cup:'M7 3h10v7a5 5 0 0 1-10 0zM7 5H3v2a4 4 0 0 0 4 4m10-6h4v2a4 4 0 0 1-4 4m-5 4v4m-4 2h8',
 copy:'M9 9h12v12H9zM15 6V3H3v12h3',
 menu:'M3 6h18M3 12h18M3 18h18',
 map:'m2 6 7-3 6 3 7-3v15l-7 3-6-3-7 3zM9 3v15M15 6v15',
 save:'M12 3v12m-5-5 5 5 5-5M4 16v4h16v-4',
 screen:'M2 4h20v13H2zM12 17v4m-5 0h10',pause:'M8 5v14m8-14v14',
 share:'M5 14a2.5 2.5 0 1 1 0-5 2.5 2.5 0 0 1 0 5m13-7a2.5 2.5 0 1 1 0-5 2.5 2.5 0 0 1 0 5m0 15a2.5 2.5 0 1 1 0-5 2.5 2.5 0 0 1 0 5M7.5 10l8-4M7 13l8.5 5',
 pin:'M12 22C3 12 4 10 4 9a8 8 0 0 1 16 0c0 1 1 3-8 13M15 9a3 3 0 1 1-6 0 3 3 0 1 1 6 0',
 github:'M12 2C6.5 2 2 6.6 2 12.1c0 4.4 2.9 8.2 6.8 9.5.5.1.7-.2.7-.5v-1.9c-2.8.6-3.4-1.2-3.4-1.2-.4-1.2-1.1-1.5-1.1-1.5-.9-.6.1-.6.1-.6 1 .1 1.6 1 1.6 1 1 1.6 2.4 1.2 2.9.9.1-.7.4-1.2.7-1.4-2.3-.3-4.6-1.2-4.6-5a4 4 0 0 1 1-2.7c-.1-.3-.4-1.3.1-2.7 0 0 .9-.3 2.8 1a10 10 0 0 1 5 0c1.9-1.3 2.8-1 2.8-1 .5 1.4.2 2.4.1 2.7a4 4 0 0 1 1 2.7c0 3.9-2.3 4.7-4.6 5 .4.3.7 1 .7 2v2.7c0 .3.2.6.7.5a10 10 0 0 0-3.3-19.6Z'
}
function icon(k,size=20){
 const solid=k==='play'||k==='github'
 return '<svg class="icon" width="'+size+'" height="'+size+'" viewBox="0 0 24 24" fill="'+(solid?'currentColor':'none')+'" stroke="'+(solid?'none':'currentColor')+'" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.85" aria-hidden="true"><path d="'+paths[k]+'"/></svg>'
}
function rng(seed){return ()=>((seed=Math.imul(1664525,seed)+1013904223>>>0)/4294967296)}
// Small isometric blocks for the site, built on a 10x10 grid.
function block(kind='grass'){
 const shade={grass:['#91e15b','#7dd546','#afea66','#6cc63a','#579d31','#4e8c34','#866148','#b07b56','#6e483b','#986941'],amethyst:['#e0cafe','#c69afa','#e7d9fc','#c393f3','#9766ed','#aa76df','#9461d7','#7545c0','#693ab0','#a36ae0'],water:['#79e4fd','#65b7ec','#b3f6fd','#4dcbea','#3688ef','#3477dd','#227ed4','#44a5e7','#3461bd','#1b61b3'],honey:['#ffe593','#ffd05a','#fff2af','#fbc45a','#f6b33a','#d89129','#d48921','#fdc33d','#b55f1e','#dd782d']}[kind]
 let s='',r=rng(41)
 for(let f=0;f<3;f++){
  s+='<g transform="matrix('+['5 2.5 -5 2.5 50 0','5 2.5 0 5 0 25','5 -2.5 0 5 50 50'][f]+')">'
  for(let x=0;x<10;x++){
   let h=2+Math.floor(r()*3)
   for(let y=0;y<10;y++){
    const i=!f?Math.floor(r()*4):y<h?f+1+Math.floor(r()*3):6+Math.floor(r()*4)
    s+='<rect x="'+x+'" y="'+y+'" width="1.04" height="1.04" fill="'+shade[i]+'"/>'
   }
  }
  if(f===2)s+='<rect width="10" height="10" fill="#07172c" opacity=".26"/>'
  s+='</g>'
 }
 return '<svg viewBox="0 0 100 100" class="block" aria-hidden="true">'+s+'</svg>'
}
