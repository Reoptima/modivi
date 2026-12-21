param([string]$Exe, [string]$Out, [int]$Wait = 4, [string]$Clicks = '', [int]$Settle = 20, [string]$Folder = '')
# Starts the app (on the game folder -Folder, if given), captures only its own window (PrintWindow), optionally
# clicks (window-relative points, sent as window messages so the real mouse does not move) and captures after
# each click, reports memory, closes.
# The memory that counts is the one after -Settle seconds from the start: after a texture is made anew, the
# video driver keeps more memory for about ten seconds and then gives it back. -Settle 0 skips that wait.
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class W {
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref POINT p);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
}
"@
[void][W]::SetProcessDPIAware()
function Shot($h, $path) {
  $r = New-Object W+RECT; [void][W]::GetWindowRect($h, [ref]$r)
  $bmp = New-Object System.Drawing.Bitmap ($r.R - $r.L), ($r.B - $r.T)
  $g = [System.Drawing.Graphics]::FromImage($bmp); $dc = $g.GetHdc()
  [void][W]::PrintWindow($h, $dc, 2); $g.ReleaseHdc($dc); $g.Dispose()
  $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png); $bmp.Dispose()
  return $r
}
$p = if ($Folder) { Start-Process -FilePath $Exe -ArgumentList "`"$Folder`"" -PassThru } else { Start-Process -FilePath $Exe -PassThru }
$start = Get-Date
Start-Sleep -Seconds $Wait
$p.Refresh(); $h = $p.MainWindowHandle
if ($h -eq [IntPtr]::Zero) { "no window"; $p | Stop-Process; exit 1 }
$r = Shot $h $Out
"window {0}x{1}; working set {2:N0} MB, private {3:N0} MB, threads {4}, cpu {5:N2} s" -f ($r.R - $r.L), ($r.B - $r.T), ($p.WorkingSet64 / 1MB), ($p.PrivateMemorySize64 / 1MB), $p.Threads.Count, $p.TotalProcessorTime.TotalSeconds
$o = New-Object W+POINT; [void][W]::ClientToScreen($h, [ref]$o)
$n = 0
# -Clicks "x,y;x,y": window-relative points. "key:39" instead of a point presses a key (a Windows virtual-key
# code: 39 is the right arrow, 13 Enter, 27 Esc).
foreach ($c in ($Clicks -split ';' | Where-Object { $_ })) {
  $n++
  if ($c -like 'key:*') {
    $vk = [IntPtr][int]$c.Substring(4)
    [void][W]::PostMessage($h, 0x100, $vk, [IntPtr]1); Start-Sleep -Milliseconds 80
    [void][W]::PostMessage($h, 0x101, $vk, [IntPtr]0xC0000001L); Start-Sleep -Milliseconds 700
  } else {
    $xy = $c -split ','; $x = [int]$xy[0] - ($o.X - $r.L); $y = [int]$xy[1] - ($o.Y - $r.T)
    $l = [IntPtr](($y -shl 16) -bor ($x -band 0xFFFF))
    [void][W]::PostMessage($h, 0x200, [IntPtr]0, $l); Start-Sleep -Milliseconds 150
    [void][W]::PostMessage($h, 0x201, [IntPtr]1, $l); Start-Sleep -Milliseconds 80
    [void][W]::PostMessage($h, 0x202, [IntPtr]0, $l); Start-Sleep -Milliseconds 600
  }
  [void](Shot $h ($Out -replace '\.png$', "-$n.png"))
}
$p.Refresh(); $cpu = $p.TotalProcessorTime.TotalSeconds; Start-Sleep -Seconds 3; $p.Refresh()
"idle 3 s: cpu +{0:N2} s; working set {1:N0} MB, private {2:N0} MB" -f ($p.TotalProcessorTime.TotalSeconds - $cpu), ($p.WorkingSet64 / 1MB), ($p.PrivateMemorySize64 / 1MB)
$left = $Settle - ((Get-Date) - $start).TotalSeconds
if ($Settle -gt 0) {
  if ($left -gt 0) { Start-Sleep -Milliseconds ([int]($left * 1000)) }
  $p.Refresh()
  "settled {0} s after start: working set {1:N0} MB, private {2:N0} MB" -f $Settle, ($p.WorkingSet64 / 1MB), ($p.PrivateMemorySize64 / 1MB)
}
$p | Stop-Process
