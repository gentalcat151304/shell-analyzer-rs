param(
    [string]$Out = "$env:TEMP\sa-gui-shot.png",
    [string]$Exe = (Join-Path $PSScriptRoot "..\target\debug\shell-analyzer-gui.exe"),
    [int]$TargetPid = 0,
    [int]$WaitMs = 3500,
    [int]$CursorX = -1,
    [int]$CursorY = -1
)
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
public class Dpi {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
}
public class Win {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int cmd);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool GetCursorPos(out POINT p);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
    [DllImport("kernel32.dll")] public static extern uint GetCurrentThreadId();
}
"@
[void][Dpi]::SetProcessDPIAware()

if ($TargetPid -ne 0) {
    $proc = Get-Process -Id $TargetPid -ErrorAction Stop
} else {
    $proc = Start-Process -FilePath $Exe -PassThru
    Start-Sleep -Milliseconds $WaitMs
}
$hwnd = [IntPtr]::Zero
for ($i = 0; $i -lt 40; $i++) {
    $proc.Refresh()
    $hwnd = $proc.MainWindowHandle
    if ($hwnd -ne [IntPtr]::Zero) { break }
    Start-Sleep -Milliseconds 250
}
if ($hwnd -eq [IntPtr]::Zero) { Write-Output "NO_WINDOW pid=$($proc.Id)"; exit 1 }

# 置顶 + 附加输入线程后抢占前台，避免截到其它窗口
$topmost = [IntPtr]::new(-1)
$notopmost = [IntPtr]::new(-2)
[void][Win]::SetWindowPos($hwnd, $topmost, 0, 0, 0, 0, 0x0003)
[void][Win]::ShowWindow($hwnd, 9)
$fgPid = 0
$fg = [Win]::GetForegroundWindow()
$fgTid = [Win]::GetWindowThreadProcessId($fg, [ref]$fgPid)
$myTid = [Win]::GetCurrentThreadId()
[void][Win]::AttachThreadInput($myTid, $fgTid, $true)
[void][Win]::SetForegroundWindow($hwnd)
[void][Win]::BringWindowToTop($hwnd)
[void][Win]::AttachThreadInput($myTid, $fgTid, $false)
Start-Sleep -Milliseconds 700

$oldPos = New-Object Win+POINT
$hasOld = [void][Win]::GetCursorPos([ref]$oldPos)
if ($CursorX -ge 0 -and $CursorY -ge 0) {
    [void][Win]::SetCursorPos($CursorX, $CursorY)
    Start-Sleep -Milliseconds 600
}

$rect = New-Object Win+RECT
[void][Win]::GetWindowRect($hwnd, [ref]$rect)
$w = $rect.Right - $rect.Left
$h = $rect.Bottom - $rect.Top
$bmp = New-Object System.Drawing.Bitmap $w, $h
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.CopyFromScreen($rect.Left, $rect.Top, 0, 0, $bmp.Size)
$bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $bmp.Dispose()
if ($CursorX -ge 0 -and $CursorY -ge 0) { [void][Win]::SetCursorPos($oldPos.X, $oldPos.Y) }
[void][Win]::SetWindowPos($hwnd, $notopmost, 0, 0, 0, 0, 0x0003)
$fgOk = ([Win]::GetForegroundWindow() -eq $hwnd)
Write-Output "SHOT $Out ${w}x${h} pid=$($proc.Id) foreground=$fgOk"
