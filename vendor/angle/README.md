# ANGLE

OpenGL ES through Direct3D: how Modivi draws its window on a Windows computer whose own OpenGL does not start
(`src/os/direct3d.rs`). Both libraries go into `Modivi.exe` as they are here, packed by gzip. The Linux and macOS builds do
not have them.

- **Where from:** `electron-v43.10.1-win32-x64.zip` of <https://github.com/electron/electron/releases/tag/v43.10.1>. The
  ANGLE project publishes no builds of its own.
- **The archive's SHA-256**, also in `SHASUMS256.txt` of that release:
  `ff9986831bf094c492caa2cfc34c0a8a769841f0973866f23f24388b8041c15a`
- **Version:** ANGLE 2.1.28111, git hash f1045d217ab8.
- **Unchanged.** `SHA256SUMS.txt` has the SHA-256 of both files as they are in the archive. Modivi compares it before each
  use, and so does the test `only_the_packed_ones`. By hand: `gzip -dk *.gz && sha256sum -c SHA256SUMS.txt`.
- **Licences:** `THIRD-PARTY-NOTICES.md`, "ANGLE".

## A newer version

Take both files from one archive of Electron and check the archive against the release's `SHASUMS256.txt`. Pack them with
`gzip -9n`, write the new sums into `SHA256SUMS.txt`, the new address and version here, and the texts of the new
`LICENSES.chromium.html` into the notices. Then look at Modivi's window, map and 3D through them. Electron 44 and later have
no separate `libEGL.dll` and `libGLESv2.dll`.
