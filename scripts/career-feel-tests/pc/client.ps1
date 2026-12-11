# client.ps1: the test client (F:\ls-feelp\hl copy, never the user's game) joins the test server and
# takes window screenshots on request: write a name into F:\ls-feelp\shot.req, get F:\ls-feelp\shots\<name>.png
# and shot.ack. "quit" in shot.req ends it. Ends by itself after 45 minutes.
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices; using System.Text;
public class U {
 [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
 [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
 [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h,int c);
 [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h,out RECT r);
 [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h,out RECT r);
 [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h,ref POINT p);
 [DllImport("user32.dll")] public static extern void keybd_event(byte vk,byte sc,int f,int e);
 [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
 [DllImport("user32.dll")] public static extern IntPtr OpenInputDesktop(int f,bool i,uint a);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern bool GetUserObjectInformationW(IntPtr h,int i,byte[] b,int n,out int need);
 [DllImport("user32.dll")] public static extern bool CloseDesktop(IntPtr h);
 [DllImport("user32.dll")] public static extern void mouse_event(int f,int x,int y,int d,int e);
 public struct RECT { public int L,T,R,B; } public struct POINT { public int X,Y; }
}
"@
function DeskName { $h=[U]::OpenInputDesktop(0,$false,1); if($h -eq [IntPtr]::Zero){return "none"}; $b=New-Object byte[] 256;$n=0;[U]::GetUserObjectInformationW($h,2,$b,256,[ref]$n)|Out-Null; [U]::CloseDesktop($h)|Out-Null; ([Text.Encoding]::Unicode.GetString($b,0,$n)) -replace '[^A-Za-z]','' }
[U]::SetProcessDPIAware() | Out-Null
$D='F:\ls-feelp'; New-Item -ItemType Directory -Force "$D\shots" | Out-Null
Remove-Item "$D\shot.req","$D\shot.ack" -EA 0
$port = (Get-Content "$D\client.port" -EA 0); if (-not $port) { $port = 27720 }
$p = Start-Process -FilePath "$D\hl\hl.exe" -WorkingDirectory "$D\hl" -ArgumentList "-game cstrike -window -w 1024 -h 768 -noforcemparms -nojoy -novid +cl_filterstuffcmd 0 +con_notifytime 8 +connect 127.0.0.1:$port" -PassThru
"client pid $($p.Id)"
$p.PriorityClass = 'BelowNormal'
$end = (Get-Date).AddMinutes(45)
function Win { $p.Refresh(); $p.MainWindowHandle }
function Shot($name) {
  $h = Win; if ($h -eq [IntPtr]::Zero) { return "no window" }
  [U]::ShowWindow($h,9) | Out-Null; [U]::SetForegroundWindow($h) | Out-Null; Start-Sleep -m 250
  $r = New-Object U+RECT; [U]::GetClientRect($h,[ref]$r) | Out-Null
  $pt = New-Object U+POINT; [U]::ClientToScreen($h,[ref]$pt) | Out-Null
  $w = $r.R - $r.L; $hh = $r.B - $r.T
  $bmp = New-Object System.Drawing.Bitmap $w,$hh
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $how = 'screen'
  try { $g.CopyFromScreen($pt.X,$pt.Y,0,0,$bmp.Size) } catch {
    # (a locked desktop: the window draws itself)
    $how = 'printwindow'
    $wr = New-Object U+RECT; [U]::GetWindowRect($h,[ref]$wr) | Out-Null
    $full = New-Object System.Drawing.Bitmap ($wr.R-$wr.L),($wr.B-$wr.T)
    $g2 = [System.Drawing.Graphics]::FromImage($full); $dc=$g2.GetHdc(); [U]::PrintWindow($h,$dc,2)|Out-Null; $g2.ReleaseHdc($dc); $g2.Dispose()
    $g.DrawImage($full, (New-Object System.Drawing.Rectangle 0,0,$w,$hh), ($pt.X-$wr.L), ($pt.Y-$wr.T), $w, $hh, [System.Drawing.GraphicsUnit]::Pixel); $full.Dispose()
  }
  $bmp.Save("$D\shots\$name.png",[System.Drawing.Imaging.ImageFormat]::Png); $g.Dispose(); $bmp.Dispose()
  "shot $name ${w}x$hh $how desk=$(DeskName)"
}
while ((Get-Date) -lt $end -and -not $p.HasExited) {
  if (Test-Path "$D\shot.req") {
    $req = (Get-Content "$D\shot.req" -Raw).Trim(); Remove-Item "$D\shot.req"
    if ($req -eq 'quit') { break }
    if ($req -like 'key:*') { $vk=[byte][int]($req.Substring(4)); $h=Win; [U]::SetForegroundWindow($h)|Out-Null; Start-Sleep -m 150; [U]::keybd_event($vk,0,0,0); Start-Sleep -m 80; [U]::keybd_event($vk,0,2,0); "key $vk" | Out-File "$D\shot.ack" }
    else { (Shot $req) | Out-File "$D\shot.ack" }
  }
  Start-Sleep -m 150
}
if (-not $p.HasExited) { $p.CloseMainWindow() | Out-Null; Start-Sleep 5; if (-not $p.HasExited) { $p.Kill() } }
"client done"
