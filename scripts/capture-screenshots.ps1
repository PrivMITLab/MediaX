# Captures crisp, unclipped real screenshots of the running MediaX desktop app
# on Windows using Win32 PrintWindow(PW_RENDERFULLCONTENT) + MEDIAX_START_PAGE.
# Never captures the Windows taskbar or off-screen white bars even on 1024x768 runners.
param(
    [string]$Exe = "target\release\MediaX.exe",
    [string]$OutDir = "docs\screenshots",
    [int]$SettleMs = 1100,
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
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hWnd, IntPtr hdcBlt, uint nFlags);
    [DllImport("user32.dll")] public static extern int GetSystemMetrics(int nIndex);

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Ansi)]
    public struct DEVMODE {
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string dmDeviceName;
        public short dmSpecVersion;
        public short dmDriverVersion;
        public short dmSize;
        public short dmDriverExtra;
        public int dmFields;
        public int dmPositionX;
        public int dmPositionY;
        public int dmDisplayOrientation;
        public int dmDisplayFixedOutput;
        public short dmColor;
        public short dmDuplex;
        public short dmYResolution;
        public short dmTTOption;
        public short dmCollate;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string dmFormName;
        public short dmLogPixels;
        public int dmBitsPerPel;
        public int dmPelsWidth;
        public int dmPelsHeight;
        public int dmDisplayFlags;
        public int dmDisplayFrequency;
        public int dmICMMethod;
        public int dmICMIntent;
        public int dmMediaType;
        public int dmDitherType;
        public int dmReserved1;
        public int dmReserved2;
        public int dmPanningWidth;
        public int dmPanningHeight;
    }
    [DllImport("user32.dll", CharSet = CharSet.Ansi)]
    public static extern bool EnumDisplaySettings(string deviceName, int modeNum, ref DEVMODE devMode);
    [DllImport("user32.dll", CharSet = CharSet.Ansi)]
    public static extern int ChangeDisplaySettings(ref DEVMODE devMode, int flags);

    public static string EnsureDesktopResolution(int minW, int minH) {
        int curW = GetSystemMetrics(0), curH = GetSystemMetrics(1);
        if (curW >= minW && curH >= minH) return curW + "x" + curH + " (already large enough)";
        DEVMODE best = new DEVMODE();
        bool found = false;
        int bestScore = int.MaxValue;
        int i = 0;
        DEVMODE dm = new DEVMODE();
        dm.dmSize = (short)Marshal.SizeOf(typeof(DEVMODE));
        while (EnumDisplaySettings(null, i, ref dm)) {
            i++;
            if (dm.dmPelsWidth < minW || dm.dmPelsHeight < minH) continue;
            if (dm.dmBitsPerPel < 32) continue;
            // Prefer the smallest mode that fits (closest to 1280x800) to stay fast.
            int score = (dm.dmPelsWidth - minW) + (dm.dmPelsHeight - minH);
            if (score < bestScore) { best = dm; bestScore = score; found = true; }
        }
        if (!found) return curW + "x" + curH + " (no larger mode available)";
        DEVMODE apply = best;
        apply.dmSize = (short)Marshal.SizeOf(typeof(DEVMODE));
        apply.dmFields = 0x80000 | 0x100000; // DM_PELSWIDTH | DM_PELSHEIGHT
        int rc = ChangeDisplaySettings(ref apply, 0);
        if (rc != 0) return curW + "x" + curH + " (ChangeDisplaySettings failed rc=" + rc + ")";
        System.Threading.Thread.Sleep(700);
        return GetSystemMetrics(0) + "x" + GetSystemMetrics(1) + " (changed to " + apply.dmPelsWidth + "x" + apply.dmPelsHeight + ")";
    }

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

# GitHub-hosted Windows runners default to a 1024x768 virtual display, which is
# smaller than the app's 1180x760 window (causing clipped/blank right edges).
# Switch to the smallest larger mode available, and fit the window if impossible.
$resInfo = [MediaXNative]::EnsureDesktopResolution(1280, 800)
$screenW = [MediaXNative]::GetSystemMetrics(0)
$screenH = [MediaXNative]::GetSystemMetrics(1)
Write-Host "Display: $resInfo (metrics ${screenW}x${screenH})"
$targetW = [Math]::Min(1180, $screenW)
$targetH = [Math]::Min(760, $screenH - 48)
if ($targetW -lt 1180 -or $targetH -lt 760) {
    Write-Warning "Screen is ${screenW}x${screenH}; capturing at ${targetW}x${targetH} instead of 1180x760"
}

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
    Start-Sleep -Milliseconds 1500
} finally {
    Close-App $warm $warmHwnd
}

# 2. Capture every page cleanly at 1180x760 using PrintWindow (PW_RENDERFULLCONTENT = 2).
#    Falls back to CopyFromScreen clamped to the actual window rect if PrintWindow fails.
$pages = @(
    @{ index = 0;  name = "01-dashboard.png";       extraMs = 3000 },
    @{ index = 1;  name = "02-new-download.png";    extraMs = 0 },
    @{ index = 5;  name = "03-format-explorer.png"; extraMs = 0 },
    @{ index = 6;  name = "04-queue.png";           extraMs = 0 },
    @{ index = 7;  name = "05-playlists.png";       extraMs = 0 },
    @{ index = 8;  name = "06-audio-studio.png";    extraMs = 0 },
    @{ index = 9;  name = "07-ffmpeg-converter.png"; extraMs = 0 },
    @{ index = 10; name = "08-media-library.png";   extraMs = 0 },
    @{ index = 11; name = "09-history.png";         extraMs = 0 },
    @{ index = 12; name = "10-settings.png";        extraMs = 0 },
    @{ index = 13; name = "11-advanced.png";        extraMs = 0 },
    @{ index = 14; name = "12-diagnostics.png";     extraMs = 1200 },
    @{ index = 2;  name = "13-social-media.png";    extraMs = 0 },
    @{ index = 3;  name = "14-image-downloader.png"; extraMs = 0 },
    @{ index = 4;  name = "15-live-streams.png";    extraMs = 0 },
    @{ index = 15; name = "16-terminal.png";        extraMs = 0 }
)

$hashes = @()
foreach ($entry in $pages) {
    $env:MEDIAX_START_PAGE = "$($entry.index)"
    $p = Start-Process -FilePath $fullExe -PassThru
    $h = [IntPtr]::Zero
    try {
        $h = Wait-ForWindow $p 30
        [MediaXNative]::ShowWindow($h, 9) | Out-Null
        [MediaXNative]::SetWindowPos($h, [IntPtr]::Zero, 0, 0, $targetW, $targetH, 0x0040) | Out-Null
        [MediaXNative]::SetForegroundWindow($h) | Out-Null
        Start-Sleep -Milliseconds ($SettleMs + $entry.extraMs)

        $r = New-Object MediaXNative+RECT
        [MediaXNative]::GetWindowRect($h, [ref]$r) | Out-Null
        $w = [Math]::Max(1, $r.Right - $r.Left)
        $hh = [Math]::Max(1, $r.Bottom - $r.Top)
        $bmp = New-Object System.Drawing.Bitmap($w, $hh)
        $gfx = [System.Drawing.Graphics]::FromImage($bmp)
        $hdc = $gfx.GetHdc()
        $ok = [MediaXNative]::PrintWindow($h, $hdc, 2)
        $gfx.ReleaseHdc($hdc)
        if (-not $ok) {
            Write-Warning "PrintWindow failed for $($entry.name); falling back to CopyFromScreen"
            $gfx.CopyFromScreen($r.Left, $r.Top, 0, 0, [System.Drawing.Size]::new($w, $hh))
        }
        $gfx.Dispose()
        $path = Join-Path $OutDir $entry.name
        $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
        $bmp.Dispose()
        $md5 = (Get-FileHash $path -Algorithm MD5).Hash
        Write-Host "Saved $($entry.name) [page $($entry.index)] (${w}x${hh}, PrintWindow=$ok, md5 $md5)"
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
