// SPDX-License-Identifier: GPL-3.0-or-later
// The home page in each language: its file and what search results and link previews say of it. The previews are made
// by programs that run no scripts, so build-pages.cjs writes these words into the pages themselves.
const front={
 en:{file:'index.html',title:'Modivi · Mod manager for Minecraft',
  text:'Modivi is a mod manager for Minecraft: Java Edition. Update mods, spot conflicts and explore saved worlds in 3D. Keep the launcher you already use.'},
 ru:{file:'ru.html',title:'Modivi · Менеджер модов для Minecraft',
  text:'Modivi — менеджер модов для Minecraft: Java Edition. Обновляй моды, находи конфликты и открывай миры в 3D. Modivi работает с твоим лаунчером.'}
}
if(typeof module==='object')module.exports=front
