param(
    [ValidateSet("Base","Simulacion","Real")][string]$Escenario = "Base",
    [ValidateRange(10,7200)][int]$Segundos = 300,
    [string]$Destino = "$PSScriptRoot\mediciones"
)
$ErrorActionPreference = "Stop"
if (-not ("PulsoMetrica" -as [type])) {
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class PulsoMetrica {
    [StructLayout(LayoutKind.Sequential)]
    public struct Mem {
        public uint size,load;
        public ulong total,available,page,freePage,virt,freeVirt,extended;
    }
    [DllImport("kernel32.dll")] static extern bool GlobalMemoryStatusEx(ref Mem data);
    [DllImport("kernel32.dll")] static extern bool GetSystemTimes(out long idle,out long kernel,out long user);
    public static long[] Read() {
        long i,k,u;
        var m = new Mem();
        m.size=(uint)Marshal.SizeOf(typeof(Mem));
        if(!GlobalMemoryStatusEx(ref m) || !GetSystemTimes(out i,out k,out u)) throw new Exception("Win32");
        return new long[]{i,k+u,(long)m.total,(long)m.available};
    }
}
'@
}
$instances = @(Get-Process -Name pulso -ErrorAction SilentlyContinue)
if ($Escenario -eq 'Base' -and $instances.Count) { throw "Sali de PULSO antes de medir la base." }
if ($Escenario -ne 'Base' -and $instances.Count -ne 1) { throw "Se necesita una sola instancia de PULSO." }
$process = $instances | Select-Object -First 1
$null = New-Item -ItemType Directory -Force -Path $Destino
$file = Join-Path $Destino ("{0}-{1}.csv" -f $Escenario,(Get-Date -Format "yyyyMMdd-HHmmss"))
$previous = [PulsoMetrica]::Read()
$cpu0=0
if ($process) { $cpu0=$process.TotalProcessorTime.TotalSeconds }
$watch=[Diagnostics.Stopwatch]::StartNew()
$results=while ($watch.Elapsed.TotalSeconds -lt $Segundos) {
    Start-Sleep -Milliseconds 2000
    $raw=[PulsoMetrica]::Read()
    $elapsed=$watch.Elapsed.TotalSeconds
    $systemCpu = 100*(1-($raw[0]-$previous[0])/($raw[1]-$previous[1]))
    $previous=$raw
    $ws=$private=$avg=$null
    if ($process) {
        $process.Refresh()
        if ($process.HasExited) { throw "PULSO se cerro durante la medicion." }
        $avg=100*($process.TotalProcessorTime.TotalSeconds-$cpu0)/$elapsed/[Environment]::ProcessorCount
        $ws=$process.WorkingSet64/1MB
        $private=$process.PrivateMemorySize64/1MB
    }
    [pscustomobject]@{
        Tiempo_s=[math]::Round($elapsed,3)
        CPU_Windows_pct=[math]::Round($systemCpu,3)
        RAM_Windows_pct=[math]::Round(100*(1-$raw[3]/$raw[2]),3)
        Total_MiB=[math]::Round($raw[2]/1MB,2)
        Libre_MiB=[math]::Round($raw[3]/1MB,2)
        PULSO_CPU_acumulada_pct=$avg
        PULSO_WS_MiB=$ws
        PULSO_Privada_MiB=$private
    }
}
$results | Export-Csv -NoTypeInformation -Encoding UTF8 -Path $file
$results | Measure-Object -Property CPU_Windows_pct,RAM_Windows_pct,Libre_MiB -Average -Minimum -Maximum | Format-Table Property,Average,Minimum,Maximum
if ($process) {
    $results | Measure-Object -Property PULSO_WS_MiB,PULSO_Privada_MiB -Average -Maximum | Format-Table Property,Average,Maximum
    "CPU media PULSO (%) = " + $results[-1].PULSO_CPU_acumulada_pct
}
"CSV = $file"
