# Rekam adegan pembuka video di desktop Windows: klik ganda ikon -> Pit Studio terbuka -> View -> Full screen (F11).
# Dijalankan di mesin uji sekali pakai (.github/workflows/rekam-desktop-ps.yml), JANGAN di komputer kerja: pintasan desktop lain dihapus.
# Pakai: rekam_desktop.ps1 <ps-app.exe> <folder hasil>. Hasil: desktop.mp4 + waktu.txt (detik tiap kejadian, untuk gabung_pembuka.sh)
param([string]$Exe, [string]$Hasil)
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Windows.Forms, UIAutomationClient, UIAutomationTypes
Add-Type @"
using System; using System.Diagnostics; using System.Threading; using System.Runtime.InteropServices;
public static class W {
  [StructLayout(LayoutKind.Sequential)] public struct P { public int X, Y; }
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern bool GetCursorPos(out P p);
  [DllImport("user32.dll")] static extern void mouse_event(uint f, int x, int y, int d, IntPtr e);
  [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref P p);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int n);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("winmm.dll")] static extern uint timeBeginPeriod(uint p);
  // gerak tangan: percepatan halus + sedikit lengkung
  public static void Gerak(double x, double y, double ms) {
    timeBeginPeriod(1); P a; GetCursorPos(out a); double dx = x - a.X, dy = y - a.Y; var s = Stopwatch.StartNew();
    while (true) {
      double u = Math.Min(s.Elapsed.TotalMilliseconds / ms, 1), e = u*u*u*(10 - 15*u + 6*u*u), k = 0.06*Math.Sin(Math.PI*e);
      SetCursorPos((int)Math.Round(a.X + dx*e - dy*k), (int)Math.Round(a.Y + dy*e + dx*k));
      if (u >= 1) return; Thread.Sleep(5);
    }
  }
  public static void Klik() { mouse_event(2,0,0,0,IntPtr.Zero); Thread.Sleep(70); mouse_event(4,0,0,0,IntPtr.Zero); }
}
"@
[W]::SetProcessDPIAware() | Out-Null
New-Item -ItemType Directory -Force $Hasil | Out-Null; $Hasil = (Resolve-Path $Hasil).Path
Set-DisplayResolution -Width 1920 -Height 1080 -Force -ErrorAction Continue
# folder aplikasi portabel + pintasan di desktop
$d = "$env:PUBLIC\Pit Studio"; New-Item -ItemType Directory -Force $d, "$d\cad" | Out-Null
Copy-Item $Exe "$d\PitStudio.exe"; Set-Content "$d\PitStudio_bahasa.txt" "en"
$dt = [Environment]::GetFolderPath("Desktop")
Remove-Item "$dt\*.lnk", "$env:PUBLIC\Desktop\*.lnk" -ErrorAction SilentlyContinue
$l = (New-Object -ComObject WScript.Shell).CreateShortcut("$dt\Pit Studio.lnk")
$l.TargetPath = "$d\PitStudio.exe"; $l.WorkingDirectory = $d; $l.Save()
# aplikasi dibuka oleh Explorer, jadi kaitnya lewat variabel pengguna (Explorer diberi tahu Windows)
$kait = @{ PITSTUDIO_NASKAH = "pamer4_awal"; PITSTUDIO_ZOOM = "1.1"; PITSTUDIO_UKURAN = "1300x740"; PITSTUDIO_CADANGAN_DIR = "$d\cad" }
$kait.GetEnumerator() | ForEach-Object { [Environment]::SetEnvironmentVariable($_.Key, $_.Value, "User") }
# jendela lain (terminal mesin uji) disembunyikan, bukan ditutup
Get-Process | Where-Object { $_.MainWindowHandle -ne 0 -and $_.ProcessName -ne "explorer" } | ForEach-Object { Write-Host "sembunyikan $($_.ProcessName)"; [W]::ShowWindow($_.MainWindowHandle, 0) | Out-Null }
Start-Sleep 8
$c = New-Object System.Windows.Automation.PropertyCondition ([System.Windows.Automation.AutomationElement]::NameProperty), "Pit Studio"
$i = [System.Windows.Automation.AutomationElement]::RootElement.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $c)
if (-not $i) { throw "ikon Pit Studio tidak ada di desktop" }
$r = $i.Current.BoundingRectangle; Write-Host "ikon: $r"
[W]::SetCursorPos(1180, 640) | Out-Null
$f = New-Object Diagnostics.ProcessStartInfo "ffmpeg", "-y -loglevel error -f gdigrab -framerate 30 -draw_mouse 1 -video_size 1920x1080 -i desktop -c:v libx264 -preset ultrafast -crf 10 -pix_fmt yuv420p `"$Hasil\desktop.mp4`""
$f.RedirectStandardInput = $true; $f.UseShellExecute = $false; $f.CreateNoWindow = $true
$ff = [Diagnostics.Process]::Start($f); $t = [Diagnostics.Stopwatch]::StartNew()
function Catat($n) { "$n $($t.Elapsed.TotalSeconds.ToString('0.00', [cultureinfo]::InvariantCulture))" | Tee-Object -Append "$Hasil\waktu.txt" }
Remove-Item "$Hasil\waktu.txt" -ErrorAction SilentlyContinue
Start-Sleep 3; Catat gerak
[W]::Gerak($r.X + $r.Width / 2, $r.Y + $r.Height * 0.4, 1300); Start-Sleep -Milliseconds 350
Catat klik; [W]::Klik(); Start-Sleep -Milliseconds 110; [W]::Klik()
$p = $null
while ($t.Elapsed.TotalSeconds -lt 60 -and -not ($p -and $p.MainWindowHandle -ne 0)) { Start-Sleep -Milliseconds 100; $p = Get-Process PitStudio -ErrorAction SilentlyContinue }
if (-not $p) { throw "Pit Studio tidak terbuka" }
Catat terbuka
Start-Sleep 1; [W]::Gerak(1000, 620, 900)
Start-Sleep 25; Catat siap
# letak tombol di dalam jendela (titik antarmuka x zoom 1,1); sama dengan tangkapan layar penuh
function Tuju($x, $y, $ms) { $q = New-Object W+P; $q.X = $x; $q.Y = $y; [W]::ClientToScreen($p.MainWindowHandle, [ref]$q) | Out-Null; [W]::Gerak($q.X, $q.Y, $ms) }
Tuju 527 17 1000; Start-Sleep -Milliseconds 250; [W]::Klik(); Start-Sleep -Milliseconds 900
Tuju 562 49 450; Start-Sleep -Milliseconds 350; Catat penuh; [W]::Klik()
Start-Sleep 2; [W]::Gerak(836, 704, 1000)
Start-Sleep 5; Catat selesai
$ff.StandardInput.Write("q"); $ff.WaitForExit(30000) | Out-Null
$p.Refresh(); Write-Host "menjawab: $($p.Responding)"; $p.Kill()
$kait.Keys | ForEach-Object { [Environment]::SetEnvironmentVariable($_, $null, "User") }
