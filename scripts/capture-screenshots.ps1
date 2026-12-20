# Captures real screenshots of the running MediaX desktop app on Windows
# using deterministic MEDIAX_START_PAGE launches (no flaky sidebar clicks).
# Used by .github/workflows/screenshots.yml and runnable locally:
#   pwsh scripts/capture-screenshots.ps1 -Exe target\release\MediaX.exe -OutDir docs\screenshots
param(
    [string]$Exe = "target\release\MediaX.exe",
    [string]$OutDir = "docs\screenshots",
    [int]$SettleMs = 900,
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
    public delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumWindowsProc cb, IntPtr lParam);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr hWnd, StringBuilder sb, int max);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern IntPtr GetWindow(IntPtr hWnd, uint cmd);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hWnd, IntPtr after, int X, int Y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int cmd);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam);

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

$appData = Join-Path $env:APPDATA "MediaX"
if (Test-Path $appData) {
    Get-ChildItem $appData -Force | Where-Object { $_.Name -ne "bin" } | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
}

$env:SLINT_BACKEND = "winit-software"
$fullExe = (Resolve-Path $Exe).Path

function Wait-ForWindow([System.Diagnostics.Process]$p, [int]$timeoutSec = 30) {
    for ($i = 0; $i -lt ($timeoutSec * 2); $i++) {
        Start-Sleep -Milliseconds 500
        if ($p.HasExited) { throw "MediaX exited before showing a window (exit code $($p.ExitCode))" }
        $h = [MediaXNative]::FindWindow($p.Id, "MediaX", 700, 450)
        if ($h -ne [IntPtr]::Zero) { return $h }
    }
    throw "MediaX window did not appear within ${timeoutSec}s"
}

function Close-App([System.Diagnostics.Process]$p, [IntPtr]$h) {
    if ($p -and -not $p.HasExited) {
        if ($h -ne [IntPtr]::Zero) {
            [MediaXNative]::PostMessage($h, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null
        }
        if (-not $p.WaitForExit(4000)) {
            Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue
        }
    }
}

# 1. Warm up once on Dashboard to finish first-run engine setup (yt-dlp/ffmpeg/ffprobe).
$env:MEDIAX_START_PAGE = "0"
Write-Host "Warming up $fullExe for engine setup..."
$warm = Start-Process -FilePath $fullExe -PassThru
$warmHwnd = [IntPtr]::Zero
try {
    $warmHwnd = Wait-ForWindow $warm 30
    $binDir = Join-Path $appData "bin"
    $need = @("yt-dlp.exe", "ffmpeg.exe", "ffprobe.exe")
    $deadline = (Get-Date).AddSeconds($EngineTimeoutSec)
    while ((Get-Date) -lt $deadline) {
        $present = @($need | Where-Object { Test-Path (Join-Path $binDir $_) })
        if ($present.Count -eq $need.Count) {
            Write-Host "Engines present: $($need -join ', ')"
            break
        }
        Start-Sleep -Seconds 2
    }
    Start-Sleep -Milliseconds 1200
} finally {
    Close-App $warm $warmHwnd
}

# 2. Capture every page deterministically via MEDIAX_START_PAGE.
# Maps current main.slint page indices (0..15) to canonical docs/screenshots/ filenames.
$pages = @(
    @{ index = 0;  name = "01-dashboard.png" },
    @{ index = 1;  name = "02-new-download.png" },
    @{ index = 5;  name = "03-format-explorer.png" },
    @{ index = 6;  name = "04-queue.png" },
    @{ index = 7;  name = "05-playlists.png" },
    @{ index = 8;  name = "06-audio-studio.png" },
    @{ index = 9;  name = "07-ffmpeg-converter.png" },
    @{ index = 10; name = "08-media-library.png" },
    @{ index = 11; name = "09-history.png" },
    @{ index = 12; name = "10-settings.png" },
    @{ index = 13; name = "11-advanced.png" },
    @{ index = 14; name = "12-diagnostics.png" },
    @{ index = 2;  name = "13-social-media.png" },
    @{ index = 3;  name = "14-image-downloader.png" },
    @{ index = 4;  name = "15-live-streams.png" },
    @{ index = 15; name = "16-terminal.png" }
)

$hashes = @()
foreach ($entry in $pages) {
    $env:MEDIAX_START_PAGE = "$($entry.index)"
    $p = Start-Process -FilePath $fullExe -PassThru
    $h = [IntPtr]::Zero
    try {
        $h = Wait-ForWindow $p 30
        [MediaXNative]::ShowWindow($h, 9) | Out-Null
        [MediaXNative]::SetWindowPos($h, [IntPtr]::Zero, 0, 0, 1180, 760, 0x0040) | Out-Null
        [MediaXNative]::SetForegroundWindow($h) | Out-Null
        Start-Sleep -Milliseconds $SettleMs

        $r = New-Object MediaXNative+RECT
        [MediaXNative]::GetWindowRect($h, [ref]$r) | Out-Null
        $w = $r.Right - $r.Left
        $hh = $r.Bottom - $r.Top
        $bmp = New-Object System.Drawing.Bitmap($w, $hh)
        $gfx = [System.Drawing.Graphics]::FromImage($bmp)
        $gfx.CopyFromScreen($r.Left, $r.Top, 0, 0, [System.Drawing.Size]::new($w, $hh))
        $gfx.Dispose()
        $path = Join-Path $OutDir $entry.name
        $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
        $bmp.Dispose()
        $md5 = (Get-FileHash $path -Algorithm MD5).Hash
        Write-Host "Saved $($entry.name) [page $($entry.index)] (${w}x${hh}, md5 $md5)"
        $hashes += $md5
    } finally {
        Close-App $p $h
    }
}

$unique = ($hashes | Sort-Object -Unique).Count
Write-Host "Captured $($hashes.Count) frames ($unique unique)"
if ($unique -lt 14) {
    throw "Only $unique unique screenshots out of $($hashes.Count) - expected at least 14 distinct pages"
}
