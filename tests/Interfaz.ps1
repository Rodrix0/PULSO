param([int]$Medir = 0, [switch]$Captura)
$ErrorActionPreference="Stop"
$root=Split-Path -Parent $PSScriptRoot
if (Get-Process -Name pulso -ErrorAction SilentlyContinue) {throw "Sali antes de PULSO."}
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public class PulsoPrueba {
    [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr c);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string c,string t);
    [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr w,int id);
    [DllImport("user32.dll")] public static extern IntPtr SendMessageW(IntPtr w,uint m,IntPtr wp,IntPtr lp);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr w);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr w,out uint p);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr w,IntPtr dc,int flags);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr w,[Out] int[] r);
}
'@
$test=Join-Path $root (".tools\smoke-"+[guid]::NewGuid())
$null=New-Item -ItemType Directory -Force -Path $test
$info=[Diagnostics.ProcessStartInfo]::new()
$info.FileName=Join-Path $root 'target\release\pulso.exe'
$info.Arguments='--tray'
$info.WindowStyle='Hidden'
$info.UseShellExecute=$false
$info.EnvironmentVariables['LOCALAPPDATA']=$test
$p=[Diagnostics.Process]::Start($info)
function Send-PulsoCommand([int]$id) {
    $null=[PulsoPrueba]::SendMessageW($win,273,$id,0)
}
function Read-PulsoCount {
    [PulsoPrueba]::SendMessageW([PulsoPrueba]::GetDlgItem($win,40),395,0,0).ToInt32()
}
$verified=$false
try {
    for($i=0;$i -lt 40;$i++){
        Start-Sleep -Milliseconds 250
        $win=[PulsoPrueba]::FindWindow("PulsoDesktopPhase1","PULSO")
        [uint32]$owner=0
        $null=[PulsoPrueba]::GetWindowThreadProcessId($win,[ref]$owner)
        if($owner -eq $p.Id -and (Read-PulsoCount) -gt 0){$verified=$true;break}
    }
    if (!$verified){throw "No se encontro la ventana del proceso de prueba $($p.Id)"}
    if ([PulsoPrueba]::IsWindowVisible($win)){throw "No se pudo iniciar en la bandeja."}
    "Procesos consultados = $(Read-PulsoCount)"
    # Mensajes locales a nuestra instancia, sin suspender ni cerrar Windows.
    foreach($event in 4,18,7) {
        $handled=[PulsoPrueba]::SendMessageW($win,536,$event,0)
        if ($handled.ToInt32() -ne 1) {throw 'Fallo al gestionar energia'}
    }
    if ([PulsoPrueba]::SendMessageW($win,17,0,0).ToInt32() -ne 1){throw 'Fallo al consultar fin de sesion'}
    $null=[PulsoPrueba]::SendMessageW($win,278,1,0)
    "Suspension, reanudacion y consulta de cierre simuladas"
    if($Medir -ge 10){
        Start-Sleep -Seconds 10
        & (Join-Path $root "Medir.ps1") -Escenario Simulacion -Segundos $Medir
    }
    Send-PulsoCommand 22
    if ((Read-PulsoCount) -ne 1) {throw "Fallo al pausar."}
    Send-PulsoCommand 22
    if ((Read-PulsoCount) -lt 2) {throw "Fallo al reanudar."}
    foreach ($page in 11,12,13,14,10){
        Send-PulsoCommand $page
        "Pagina $page = $(Read-PulsoCount)"
    }
    Send-PulsoCommand 15
    $profiles=@('Equilibrado','Ahorro','Rendimiento','Personalizado')
    $list=[PulsoPrueba]::GetDlgItem($win,40)
    foreach($index in 1,2,3,0) {
        $null=[PulsoPrueba]::SendMessageW($list,390,$index,0)
        Send-PulsoCommand 20
        $actual=Get-Content -LiteralPath (Join-Path $test 'PULSO-Alpha\perfil.txt') -Raw
        if ($actual -cne $profiles[$index]) { throw "Perfil incorrecto en disco." }
        "Perfil guardado = $actual"
    }
    if($Captura) {
        Add-Type -AssemblyName System.Drawing
        $oldDpi=[PulsoPrueba]::SetThreadDpiAwarenessContext(-4)
        Send-PulsoCommand 26
        Start-Sleep -Seconds 3
        $bounds=[int[]]::new(4)
        $null=[PulsoPrueba]::GetWindowRect($win,$bounds)
        $bmp=[Drawing.Bitmap]::new(($bounds[2]-$bounds[0]),($bounds[3]-$bounds[1]))
        $g=[Drawing.Graphics]::FromImage($bmp)
        $dc=$g.GetHdc()
        $null=[PulsoPrueba]::PrintWindow($win,$dc,2)
        $g.ReleaseHdc($dc)
        $bmp.Save((Join-Path $root '.tools\interfaz.png'),[Drawing.Imaging.ImageFormat]::Png)
        $g.Dispose()
        $bmp.Dispose()
        $null=[PulsoPrueba]::SetThreadDpiAwarenessContext($oldDpi)
        Send-PulsoCommand 25
    }
} finally {
    if ($verified) {
        Send-PulsoCommand 24
        if(!$p.WaitForExit(10000)){throw "La salida no respondio."}
        "Codigo de salida = $($p.ExitCode)"
    }
}
