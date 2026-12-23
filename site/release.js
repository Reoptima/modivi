// SPDX-License-Identifier: GPL-3.0-or-later
// The release switch, the only one. While `version` is empty, nothing is published: the buttons open the window that
// says so, and "What's new" marks its versions as in development. Once a release is out, write its version ('0.1.0')
// and run build-pages.cjs. The file names are the ones .github/workflows/build.yml gives.
const release={
 version:'0.1.1',
 url:'https://github.com/Reoptima/modivi/releases/latest/download/',
 files:['Modivi.exe','modivi-linux-x86_64.tar.gz','Modivi-macos.dmg'],
 sums:'SHA256SUMS.txt'
}
// What a computer with Windows is given: first the installer, which the releases after 0.1.0 have, then the single file.
release.windows=release.version==='0.1.0'?['Modivi.exe']:['Modivi-Setup.exe','Modivi.exe']
if(typeof module==='object')module.exports=release
