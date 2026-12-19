# Captures real screenshots of the running MediaX desktop app on Windows.
# Used by .github/workflows/screenshots.yml and runnable locally:
#   pwsh scripts/capture-screenshots.ps1 -Exe target\release\MediaX.exe -OutDir docs\screenshots
param(
    [string]$Exe = "target\\release\\MediaX.exe",
    [string]$OutDir = "docs\\screenshots",
    [int]$SettleMs = 500
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms

Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class MediaXNative {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hwnd, IntPtr hdcBlt, uint nFlags);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr hWnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr hWnd, ref POINT pt);
    [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr hWnd, int X, int Y, int nWidth, int nHeight, bool bRepaint);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int X, int Y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint dwFlags, uint dx, uint dy, uint dwData, UIntPtr dwExtraInfo);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
}
"@

[MediaXNative]::SetProcessDPIAware() | Out-Null
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

# Fresh profile so every run starts from a known state (and exercises the
# real one-time engine setup).
$appData = Join-Path $env:APPDATA "MediaX"
if (Test-Path $appData) {
    # Keep downloaded engines cached between runs to avoid repeated ~80 MB fetches.
    Get-ChildItem $appData -Force | Where-Object { $_.Name -ne "bin" } | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
}
$env:SLINT_BACKEND = "winit-software"
$fullExe = (Resolve-Path $Exe).Path
Write-Host "Starting $fullExe"
$proc = Start-Process -FilePath $fullExe -PassThru

try {
    # 1. Wait for the main window.
    $hwnd = [IntPtr]::Zero
    for ($i = 0; $i -lt 120; $i++) {
        Start-Sleep -Milliseconds 250
        $proc.Refresh()
        if ($proc.HasExited) { throw "MediaX exited before showing a window (exit code $($proc.ExitCode))" }
        if ($proc.MainWindowHandle -ne [IntPtr]::Zero) { $hwnd = $proc.MainWindowHandle; break }
    }
    if ($hwnd -eq [IntPtr]::Zero) { throw "MediaX window did not appear within 30 s" }
    Write-Host "Window handle: $hwnd"

    # 2. Wait for the one-time engine setup to finish (banner disappears
    #    once setup-status is cleared); engines are cached in %APPDATA%\MediaX\bin.
    $binDir = Join-Path $appData "bin"
    for ($i = 0; $i -lt 240; $i++) {
        $yt = Test-Path (Join-Path $binDir "yt-dlp.exe")
        $ff = Test-Path (Join-Path $binDir "ffmpeg.exe")
        if ($yt -and $ff) { break }
        if ($proc.HasExited) { break }
        Start-Sleep -Seconds 1
    }
    Write-Host "Engines present: yt=$(Test-Path (Join-Path $binDir 'yt-dlp.exe')) ffmpeg=$(Test-Path (Join-Path $binDir 'ffmpeg.exe'))"
    # Let the setup banner clear and the "Engines ready" toast fade out.
    Start-Sleep -Seconds 7

    # 3. Position the window so it is fully on-screen and deterministic.
    [MediaXNative]::ShowWindow($hwnd, 9) | Out-Null   # SW_RESTORE
    $screen = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $targetW = [Math]::Min(1180, $screen.Width)
    $targetH = [Math]::Min(760, $screen.Height - 40)
    [MediaXNative]::MoveWindow($hwnd, 0, 0, $targetW, $targetH, $true) | Out-Null
    Start-Sleep -Milliseconds 600
    [MediaXNative]::SetForegroundWindow($hwnd) | Out-Null
    Start-Sleep -Milliseconds 400

    $rect = New-Object MediaXNative+RECT
    [MediaXNative]::GetWindowRect($hwnd, [ref]$rect) | Out-Null
    $winW = $rect.Right - $rect.Left
    $winH = $rect.Bottom - $rect.Top
    Write-Host "Window rect: ${winW}x${winH} at ($($rect.Left),$($rect.Top)) screen=$($screen.Width)x$($screen.Height)"

    function Save-WindowShot([string]$name) {
        $bmp = New-Object System.Drawing.Bitmap($winW, $winH)
        $gfx = [System.Drawing.Graphics]::FromImage($bmp)
        $hdc = $gfx.GetHdc()
        $ok = [MediaXNative]::PrintWindow($hwnd, $hdc, 2)
        $gfx.ReleaseHdc($hdc)
        $gfx.Dispose()

        # Detect a black/empty PrintWindow capture and fall back to a screen grab.
        $nonBlack = 0
        $samples = 0
        for ($y = 10; $y -lt $winH; $y += [Math]::Max(1, [int]($winH / 12))) {
            for ($x = 10; $x -lt $winW; $x += [Math]::Max(1, [int]($winW / 16))) {
                $c = $bmp.GetPixel($x, $y)
                $samples++
                if (($c.R + $c.G + $c.B) -gt 30) { $nonBlack++ }
            }
        }
        if (-not $ok -or ($nonBlack / [Math]::Max(1, $samples)) -lt 0.05) {
            Write-Host "PrintWindow looked empty ($ok, $nonBlack/$samples); using screen capture for $name"
            $bmp.Dispose()
            $bmp = New-Object System.Drawing.Bitmap($winW, $winH)
            $gfx = [System.Drawing.Graphics]::FromImage($bmp)
            $gfx.CopyFromScreen($rect.Left, $rect.Top, 0, 0, [System.Drawing.Size]::new($winW, $winH))
            $gfx.Dispose()
        }
        $path = Join-Path $OutDir $name
        $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
        $bmp.Dispose()
        Write-Host "Saved $path"
    }

    $wsh = New-Object -ComObject WScript.Shell
    function Send-Keys([string]$keys) {
        [MediaXNative]::SetForegroundWindow($hwnd) | Out-Null
        try { $wsh.AppActivate($proc.Id) | Out-Null } catch {}
        Start-Sleep -Milliseconds 200
        [System.Windows.Forms.SendKeys]::SendWait($keys)
        Start-Sleep -Milliseconds $SettleMs
    }

    function Invoke-ClientClick([int]$cx, [int]$cy) {
        $pt = New-Object MediaXNative+POINT
        $pt.X = $cx
        $pt.Y = $cy
        [MediaXNative]::ClientToScreen($hwnd, [ref]$pt) | Out-Null
        [MediaXNative]::SetForegroundWindow($hwnd) | Out-Null
        Start-Sleep -Milliseconds 100
        [MediaXNative]::SetCursorPos($pt.X, $pt.Y) | Out-Null
        Start-Sleep -Milliseconds 80
        [MediaXNative]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero)  # LEFTDOWN
        Start-Sleep -Milliseconds 60
        [MediaXNative]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)  # LEFTUP
        Start-Sleep -Milliseconds $SettleMs
    }

    # 4. Capture the 10 shortcut-addressable pages (Ctrl+1..9, Ctrl+0).
    $shortcutShots = @(
        @{ keys = "^1"; file = "01-dashboard.png" },
        @{ keys = "^2"; file = "02-new-download.png" },
        @{ keys = "^3"; file = "03-format-explorer.png" },
        @{ keys = "^4"; file = "04-queue.png" },
        @{ keys = "^5"; file = "05-playlists.png" },
        @{ keys = "^6"; file = "06-audio-studio.png" },
        @{ keys = "^7"; file = "07-ffmpeg-converter.png" },
        @{ keys = "^8"; file = "08-media-library.png" },
        @{ keys = "^9"; file = "09-history.png" },
        @{ keys = "^0"; file = "10-settings.png" }
    )
    foreach ($s in $shortcutShots) {
        Send-Keys $s.keys
        Save-WindowShot $s.file
    }

    # 5. The last two pages have no keyboard shortcut; click their sidebar
    #    entries. Sidebar layout (main.slint): padding 14, brand text, 8px
    #    spacer, then 38px nav buttons with 4px spacing -> first button center
    #    ~ y 71, stride 42, x ~ 109 within the 218px sidebar.
    $clientRect = New-Object MediaXNative+RECT
    [MediaXNative]::GetClientRect($hwnd, [ref]$clientRect) | Out-Null
    $navX = 109
    $firstCenterY = 71
    $stride = 42
    Invoke-ClientClick $navX ($firstCenterY + $stride * 10)   # Advanced
    Start-Sleep -Milliseconds 300
    Save-WindowShot "11-advanced.png"
    Invoke-ClientClick $navX ($firstCenterY + $stride * 11)   # Diagnostics
    Start-Sleep -Milliseconds 500
    Save-WindowShot "12-diagnostics.png"
}
finally {
    if ($proc -and -not $proc.HasExited) {
        Start-Sleep -Milliseconds 200
        $proc.CloseMainWindow() | Out-Null
        if (-not $proc.WaitForExit(3000)) { $proc.Kill() }
    }
}

$files = Get-ChildItem $OutDir -Filter *.png
Write-Host "Captured $($files.Count) screenshots in $OutDir"
if ($files.Count -lt 12) { throw "Expected 12 screenshots, got $($files.Count)" }
