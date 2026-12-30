# Installs with the installer, looks at what is there, uninstalls and looks that nothing is left. It really installs:
# run it only on a machine that is thrown away (.github/workflows/build.yml), or with an installer of another id.
param(
  [Parameter(Mandatory)] $Setup,    # the installer
  [Parameter(Mandatory)] $Exe,      # the exe that went into it
  [Parameter(Mandatory)] $Id,       # its AppId
  [Parameter(Mandatory)] $App,      # where it installs unless told otherwise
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
# The uninstaller goes on from a copy of itself for a moment.
function Invoke-Uninstall($From) {
  Invoke-Quiet "$From\unins000.exe"
  for ($i = 0; $i -lt 30 -and (Test-Path "$From\unins000.exe"); $i++) { Start-Sleep 1 }
  Start-Sleep 1
}
# Not WScript.Shell: it knows only the letters of the system's code page.
function Get-Target {
  $menu = (New-Object -ComObject Shell.Application).NameSpace((Split-Path $Shortcut))
  $menu.ParseName((Split-Path $Shortcut -Leaf)).GetLink.Path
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
Assert 'the shortcut leads to it' ((Get-Target) -eq "$App\Modivi.exe")
Assert 'the list of programs has no version' (-not (Get-ItemProperty $entry).DisplayVersion)

# An AI app keeps Modivi open, without a window, until it closes its input.
$how = New-Object Diagnostics.ProcessStartInfo "$App\Modivi.exe", '--mcp'
$how.UseShellExecute = $false
$how.RedirectStandardInput = $true
$open = [Diagnostics.Process]::Start($how)
Invoke-Quiet $Setup
Assert 'the exe goes in beside an open one' ((Get-FileHash "$App\Modivi.exe").Hash -eq (Get-FileHash $Exe).Hash)
Assert 'which goes on under another name' ((Test-Path "$App\Modivi.exe.del") -and -not $open.HasExited)

# What an update that was cut off leaves.
Set-Content "$App\Modivi.exe.old", "$App\Modivi.exe.download" 'x'
Invoke-Uninstall $App
Assert 'the open one was told to close' $open.HasExited
Assert 'nothing is left' (-not ((Test-Path $App) -or (Test-Path $Shortcut) -or (Test-Path $Desktop) -or (Test-Path $entry)))
Assert 'the player''s things stay' (Test-Path "$Kept\kept.txt")

# In a folder the player chose, with a space and Russian letters in its name (by their numbers: this file is plain ASCII).
$russian = -join [char[]](0x41C, 0x43E, 0x434, 0x44B)
$chosen = "$(Split-Path $App)\check $russian\Modivi"
Assert 'that folder is not there yet' (-not (Test-Path (Split-Path $chosen)))
foreach ($time in @('chosen', "/DIR=`"$chosen`""), @('again', ''), @('another one asked for', "/DIR=`"$App`"")) {
  $name, $ask = $time
  Invoke-Quiet $Setup $ask
  Assert "the exe is in the chosen folder ($name)" ((Get-FileHash "$chosen\Modivi.exe").Hash -eq (Get-FileHash $Exe).Hash)
  Assert "and nowhere else ($name)" (-not (Test-Path $App))
  Assert "the shortcut leads there ($name)" ((Get-Target) -eq "$chosen\Modivi.exe")
}
# Somebody else's files there stay.
New-Item -ItemType Directory "$chosen\mine" | Out-Null
Set-Content "$chosen\mine.txt", "$chosen\mine\too.txt" 'not ours'
Invoke-Uninstall $chosen
Assert 'only somebody else''s files are left' (((Get-ChildItem $chosen -Recurse -Force).Name | Sort-Object) -join ' ' -eq 'mine mine.txt too.txt')
Assert 'nothing else is left' (-not ((Test-Path $Shortcut) -or (Test-Path $entry)))
Remove-Item (Split-Path $chosen) -Recurse
