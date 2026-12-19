# Captures real screenshots of the running MediaX desktop app on Windows.
# Used by .github/workflows/screenshots.yml and runnable locally:
#   pwsh scripts/capture-screenshots.ps1 -Exe target\release\MediaX.exe -OutDir docs\screenshots
param(
    [string]$Exe = "target\release\MediaX.exe",
    [string]$OutDir = "docs\screenshots",
    [int]$SettleMs = 700,
    [int]$EngineTimeoutSec = 600
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms

Add-Type @"
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class MediaXNative {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
    public delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumWindowsProc cb, IntPtr lParam);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr hWnd, StringBuilder sb, int max);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern IntPtr GetWindow(IntPtr hWnd, uint cmd);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr hWnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr hWnd, ref POINT pt);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int X, int Y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int cmd);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int X, int Y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint dx, uint dy, uint data, UIntPtr extra);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam);

    // Find the real visible top-level Slint window that belongs to `pid`
    // (Process.MainWindowHandle can point at a hidden helper window).
    public static IntPtr FindWindow(int pid, string title, int minW, int minH) {
        IntPtr best = IntPtr.Zero;
        EnumWindows(delegate(IntPtr h, IntPtr l) {
            uint wp;
            GetWindowThreadProcessId(h, out wp);
            if (wp != (uint)pid || !IsWindowVisible(h) || GetWindow(h, 4) != IntPtr.Zero) return true;
            RECT r;
            if (!GetWindowRect(h, out r)) return true;
            if ((r.Right - r.Left) < minW || (r.Bottom - r.Top) < minH) return true;
            var sb = new StringBuilder(256);
            GetWindowText(h, sb, 256);
            if (sb.ToString().IndexOf(title, StringComparison.OrdinalIgnoreCase) < 0) return true;
            best = h;
            return false;
        }, IntPtr.Zero);
        return best;
    }
}
"@

[MediaXNative]::SetProcessDPIAware() | Out-Null
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

# Fresh profile (keep the engine binaries if a previous run / CI cache put
# them there, so re-runs do not re-download ~85 MB).
$appData = Join-Path $env:APPDATA "MediaX"
if (Test-Path $appData) {
    Get-ChildItem $appData -Force | Where-Object { $_.Name -ne "bin" } | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
}
$env:SLINT_BACKEND = "winit-software"
$fullExe = (Resolve-Path $Exe).Path
Write-Host "Starting $fullExe"
$proc = Start-Process -FilePath $fullExe -PassThru

function Show-AppLogs {
    $logDir = Join-Path $appData "logs"
    if (Test-Path $logDir) {
        Get-ChildItem $logDir -File | Sort-Object LastWriteTime | Select-Object -Last 2 | ForEach-Object {
            Write-Host "----- $($_.Name) (tail) -----"
            Get-Content $_.FullName -Tail 30 -ErrorAction SilentlyContinue | ForEach-Object { Write-Host $_ }
        }
    }
}

try {
    # 1. Wait for the visible top-level MediaX window.
    $hwnd = [IntPtr]::Zero
    for ($i = 0; $i -lt 60; $i++) {
        Start-Sleep -Milliseconds 500
        if ($proc.HasExited) { throw "MediaX exited before showing a window (exit code $($proc.ExitCode))" }
        $hwnd = [MediaXNative]::FindWindow($proc.Id, "MediaX", 700, 450)
        if ($hwnd -ne [IntPtr]::Zero) { break }
    }
    if ($hwnd -eq [IntPtr]::Zero) { throw "MediaX window did not appear within 30 s" }
    Write-Host "Window handle: $hwnd"

    # 2. Wait for the one-time engine setup (yt-dlp + FFmpeg + ffprobe).
    $binDir = Join-Path $appData "bin"
    $need = @("yt-dlp.exe", "ffmpeg.exe", "ffprobe.exe")
    $deadline = (Get-Date).AddSeconds($EngineTimeoutSec)
    $lastNote = [DateTime]::MinValue
    while ((Get-Date) -lt $deadline) {
        $missing = @($need | Where-Object { -not (Test-Path (Join-Path $binDir $_)) })
        if ($missing.Count -eq 0) { break }
        if ($proc.HasExited) { break }
        if (((Get-Date) - $lastNote).TotalSeconds -ge 15) {
            Write-Host "[$((Get-Date).ToString('HH:mm:ss'))] waiting for engines: $($missing -join ', ')"
            $lastNote = Get-Date
        }
        Start-Sleep -Seconds 1
    }
    $present = @($need | Where-Object { Test-Path (Join-Path $binDir $_) })
    Write-Host "Engines present: $($present -join ', ') ($($present.Count)/$($need.Count))"
    if ($present.Count -lt $need.Count) {
        Show-AppLogs
        throw "Engine setup did not finish within $EngineTimeoutSec s (missing: $($need | Where-Object { $present -notcontains $_ }))"
    }
    # Let the setup banner clear and the "Engines ready" toast fade out.
    Start-Sleep -Seconds 6

    # 3. Move the window to a deterministic on-screen rectangle and keep it
    #    above the runner's console window while capturing.
    [MediaXNative]::ShowWindow($hwnd, 9) | Out-Null   # SW_RESTORE
    $work = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
    $targetW = [Math]::Min(1180, $work.Width)
    $targetH = [Math]::Min(760, $work.Height)
    [MediaXNative]::SetWindowPos($hwnd, [IntPtr](-1), $work.X, $work.Y, $targetW, $targetH, 0x0040) | Out-Null  # HWND_TOPMOST | SWP_SHOWWINDOW
    Start-Sleep -Milliseconds 500
    [MediaXNative]::SetForegroundWindow($hwnd) | Out-Null
    Start-Sleep -Milliseconds 500

    $rect = New-Object MediaXNative+RECT
    [MediaXNative]::GetWindowRect($hwnd, [ref]$rect) | Out-Null
    $winW = $rect.Right - $rect.Left
    $winH = $rect.Bottom - $rect.Top
    $clientOrigin = New-Object MediaXNative+POINT
    $clientOrigin.X = 0; $clientOrigin.Y = 0
    [MediaXNative]::ClientToScreen($hwnd, [ref]$clientOrigin) | Out-Null
    Write-Host "Window rect: ${winW}x${winH} at ($($rect.Left),$($rect.Top)); client origin ($($clientOrigin.X),$($clientOrigin.Y)); workarea=$($work.Width)x$($work.Height)"

    function Save-WindowShot([string]$name) {
        $r = New-Object MediaXNative+RECT
        [MediaXNative]::GetWindowRect($hwnd, [ref]$r) | Out-Null
        $w = $r.Right - $r.Left
        $h = $r.Bottom - $r.Top
        $bmp = New-Object System.Drawing.Bitmap($w, $h)
        $gfx = [System.Drawing.Graphics]::FromImage($bmp)
        $gfx.CopyFromScreen($r.Left, $r.Top, 0, 0, [System.Drawing.Size]::new($w, $h))
        $gfx.Dispose()
        $path = Join-Path $OutDir $name
        $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
        $bmp.Dispose()
        $hash = (Get-FileHash $path -Algorithm MD5).Hash
        Write-Host "Saved $name (${w}x${h}, md5 $hash)"
        return $hash
    }

    function Invoke-SidebarClick([int]$index) {
        # Sidebar geometry (main.slint): 218px column, padding 14, brand text,
        # 8px spacer, 38px NavButtons with 4px spacing -> first button centre
        # at client y ~70, stride 42, x centre ~109.
        $sx = $clientOrigin.X + 109
        $sy = $clientOrigin.Y + 70 + (42 * $index)
        [MediaXNative]::SetForegroundWindow($hwnd) | Out-Null
        Start-Sleep -Milliseconds 120
        [MediaXNative]::SetCursorPos($sx, $sy) | Out-Null
        Start-Sleep -Milliseconds 150
        [MediaXNative]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero)  # LEFTDOWN
        Start-Sleep -Milliseconds 80
        [MediaXNative]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)  # LEFTUP
        Start-Sleep -Milliseconds $SettleMs
    }

    $pages = @(
        "01-dashboard.png",
        "02-new-download.png",
        "03-format-explorer.png",
        "04-queue.png",
        "05-playlists.png",
        "06-audio-studio.png",
        "07-ffmpeg-converter.png",
        "08-media-library.png",
        "09-history.png",
        "10-settings.png",
        "11-advanced.png",
        "12-diagnostics.png"
    )

    $hashes = @()
    for ($i = 0; $i -lt $pages.Count; $i++) {
        Invoke-SidebarClick $i
        $h = Save-WindowShot $pages[$i]
        if ($i -gt 0 -and $h -eq $hashes[$i - 1]) {
            Write-Warning "Screenshot $($pages[$i]) is pixel-identical to the previous page - navigation may not have registered"
        }
        $hashes += $h
    }

    $unique = ($hashes | Sort-Object -Unique).Count
    Write-Host "Captured $($hashes.Count) frames ($unique unique)"
    if ($unique -lt 10) {
        Show-AppLogs
        throw "Only $unique unique screenshots out of $($hashes.Count) - navigation clicks did not register"
    }
}
catch {
    Show-AppLogs
    throw
}
finally {
    if ($proc -and -not $proc.HasExited) {
        Start-Sleep -Milliseconds 200
        if ($hwnd -and $hwnd -ne [IntPtr]::Zero) {
            [MediaXNative]::PostMessage($hwnd, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null  # WM_CLOSE
        } else {
            $proc.CloseMainWindow() | Out-Null
        }
        if (-not $proc.WaitForExit(3000)) { $proc.Kill() }
    }
}

$files = Get-ChildItem $OutDir -Filter *.png
Write-Host "Screenshots in ${OutDir}: $($files.Count)"
if ($files.Count -lt 12) { throw "Expected 12 screenshots, got $($files.Count)" }
