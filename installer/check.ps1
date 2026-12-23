# Installs with the installer, looks at what is there, uninstalls and looks that nothing is left. It really installs:
# run it only on a machine that is thrown away (.github/workflows/build.yml), or with an installer of another id.
param(
  [Parameter(Mandatory)] $Setup,    # the installer
  [Parameter(Mandatory)] $Exe,      # the exe that went into it
  [Parameter(Mandatory)] $Id,       # its AppId
  [Parameter(Mandatory)] $App,      # where it installs
  [Parameter(Mandatory)] $Shortcut, # the shortcut it makes
  [Parameter(Mandatory)] $Desktop,  # the one on the desktop, made only when asked for
  [Parameter(Mandatory)] $Kept      # Modivi's folder with the player's things, which must stay
)
$ErrorActionPreference = 'Stop'
$entry = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\${Id}_is1"
function Assert($What, $Is) { if (-not $Is) { throw "Not so: $What" }; "ok: $What" }
function Invoke-Quiet($File, [string[]]$More) {
  $run = Start-Process $File -ArgumentList (@('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART') + @($More | Where-Object { $_ })) -PassThru -Wait
  Assert "$(Split-Path $File -Leaf) ends well" ($run.ExitCode -eq 0)
}

Assert 'nothing is installed yet' (-not ((Test-Path $App) -or (Test-Path $Shortcut) -or (Test-Path $Desktop) -or (Test-Path $entry)))
New-Item -ItemType Directory -Force $Kept | Out-Null
Set-Content "$Kept\kept.txt" 'the player''s'

# Each time over the one before: what it is asked, and whether there is a shortcut on the desktop afterwards.
foreach ($time in @('first', '', $false), @('asked for the desktop', '/DESKTOP=1', $true), @('remembers it', '', $true),
    @('the player deleted that one', '', $false), @('asked again', '/DESKTOP=1', $true)) {
  $name, $ask, $there = $time
  if (-not $there) { Remove-Item $Desktop -ErrorAction Ignore }
  Invoke-Quiet $Setup $ask
  Assert "the desktop is right ($name)" ((Test-Path $Desktop) -eq $there)
  Assert "the exe is there ($name)" ((Get-FileHash "$App\Modivi.exe").Hash -eq (Get-FileHash $Exe).Hash)
}
$leads = (New-Object -ComObject WScript.Shell).CreateShortcut($Shortcut).TargetPath
Assert 'the shortcut leads to it' ($leads -eq "$App\Modivi.exe")
Assert 'the list of programs has no version' (-not (Get-ItemProperty $entry).DisplayVersion)

# What an update that was cut off leaves.
Set-Content "$App\Modivi.exe.old", "$App\Modivi.exe.download" 'x'
Invoke-Quiet "$App\unins000.exe"
# The uninstaller goes on from a copy of itself for a moment.
for ($i = 0; $i -lt 30 -and (Test-Path $App); $i++) { Start-Sleep 1 }
Assert 'nothing is left' (-not ((Test-Path $App) -or (Test-Path $Shortcut) -or (Test-Path $Desktop) -or (Test-Path $entry)))
Assert 'the player''s things stay' (Test-Path "$Kept\kept.txt")
