# Diagnóstico de solo lectura. Exporta únicamente campos técnicos.
$ErrorActionPreference='Stop'
$root=Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$out=Join-Path $root 'mediciones\Fase3_1'
New-Item -Path $out -ItemType Directory -Force | Out-Null
function Save-PulsoTable ($name, $rows) {
    $rows | Export-Csv -LiteralPath (Join-Path $out "$name.csv") -NoTypeInformation -Encoding UTF8
    $rows | Format-Table -AutoSize | Out-String -Width 220
}
Save-PulsoTable equipo (Get-CimInstance Win32_ComputerSystem|Select-Object Manufacturer,Model,TotalPhysicalMemory)
Save-PulsoTable windows (Get-CimInstance Win32_OperatingSystem|Select-Object Caption,Version,BuildNumber,TotalVisibleMemorySize)
Save-PulsoTable cpu (Get-CimInstance Win32_Processor|Select-Object Name,NumberOfCores,NumberOfEnabledCore,NumberOfLogicalProcessors,MaxClockSpeed,CurrentClockSpeed,L2CacheSize,L3CacheSize)
Save-PulsoTable ram (Get-CimInstance Win32_PhysicalMemory|Select-Object DeviceLocator,Manufacturer,PartNumber,Capacity,ConfiguredClockSpeed,Speed,SMBIOSMemoryType)
Save-PulsoTable gpu (Get-CimInstance Win32_VideoController|Select-Object Name,DriverVersion,DriverDate,CurrentHorizontalResolution,CurrentVerticalResolution,CurrentRefreshRate,CurrentBitsPerPixel)
Save-PulsoTable disco (Get-PhysicalDisk |Select-Object FriendlyName,MediaType,BusType,Size,HealthStatus)
Save-PulsoTable volumen (Get-CimInstance Win32_LogicalDisk -Filter 'DriveType=3'|Select-Object DeviceID,Size,FreeSpace,FileSystem)
Save-PulsoTable monitor (Get-CimInstance -Namespace root/wmi WmiMonitorID|Where-Object Active|Select-Object @{n='Panel';e={($_.InstanceName -split '\\')[1]}},@{n='Nombre';e={-join [char[]]($_.UserFriendlyName|Where-Object {$_})}})
Add-Type -AssemblyName System.Windows.Forms
$bar=Get-ItemProperty 'HKCU:\Software\Microsoft\GameBar'
$plan=powercfg /getactivescheme
$overlay=(Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Power\User\PowerSchemes' -ErrorAction SilentlyContinue).ActiveOverlayAcPowerScheme
Save-PulsoTable energia ([pscustomobject]@{hora=(Get-Date -Format o);fuente=[Windows.Forms.SystemInformation]::PowerStatus.PowerLineStatus;plan=$plan;overlayAC=$overlay;AutoGameModeEnabled=$bar.AutoGameModeEnabled;AllowAutoGameMode=$bar.AllowAutoGameMode})
nvidia-smi --query-gpu=timestamp,name,driver_version,memory.total,memory.free,temperature.gpu,clocks.gr,clocks.mem,power.draw,utilization.gpu --format=csv | Set-Content -LiteralPath (Join-Path $out 'nvidia.csv') -Encoding utf8
Get-Content -LiteralPath (Join-Path $out 'nvidia.csv')
$steam=(Get-ItemProperty 'HKCU:\Software\Valve\Steam').SteamPath
$apps=Get-ChildItem -LiteralPath "$steam\steamapps" -Filter 'appmanifest_*.acf' | ForEach-Object {
    $raw=Get-Content -Raw -Encoding utf8 -LiteralPath $_.FullName
    $fields=[ordered]@{}
    foreach($k in 'appid','name','StateFlags','buildid','SizeOnDisk','installdir'){
        $fields[$k]=[regex]::Match($raw,('"' + $k + '"\s+"([^"]+)"')).Groups[1].Value
    }
    [pscustomobject]$fields
}
Save-PulsoTable steam $apps
Get-ChildItem -LiteralPath 'C:\Program Files (x86)' -Directory -Filter 'Dragon Ball*' |ForEach-Object {Get-ChildItem -LiteralPath $_.FullName -Recurse -Filter '*.exe'|Select-Object -First 6 -ExpandProperty Name}
Get-Date -Format o
