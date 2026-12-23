// SPDX-License-Identifier: GPL-3.0-or-later
// The home page in each language: its file and what search results and link previews say of it. The previews are made
// by programs that run no scripts, so build-pages.cjs writes these words into the pages themselves.
const front={
 en:{file:'index.html',title:'Modivi · Minecraft mod and world manager',
  text:'Minecraft mod manager and world tools in one app. Update mods, spot conflicts, view saved worlds in 3D and back them up. Keep the launcher you already use.'},
 ru:{file:'ru.html',title:'Modivi · Менеджер модов и миров для Minecraft',
  text:'Менеджер модов и миров для Minecraft: Java Edition. Обновляй моды, находи конфликты, открывай миры в 3D и делай их копии. Modivi работает с твоим лаунчером.'}
}
if(typeof module==='object')module.exports=front
