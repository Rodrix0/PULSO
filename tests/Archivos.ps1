$ErrorActionPreference="Stop"
$root=Split-Path -Parent $PSScriptRoot
. (Join-Path $root 'Desinstalar.ps1')
$tmp=Join-Path $root (".tools\test-files-"+[guid]::NewGuid())
$folder=Join-Path $tmp "PULSO"
New-Item -ItemType Directory -Path $folder -Force | Out-Null
$file=Join-Path $tmp 'ficticio.txt'
$log=Join-Path $folder 'acciones.log'
$other=Join-Path $folder 'conservar.txt'
$journal=Join-Path $folder 'pendientes.txt'
$profileFile=Join-Path $folder 'perfil.txt'
foreach($name in $file,$log,$other,$journal,$profileFile,"$profileFile.tmp") {Set-Content -LiteralPath $name -Value 'prueba'}
try {
    Remove-PulsoFiles -folder $folder -exe $file
    throw 'No se detecto el diario'
} catch { if ($_.Exception.Message -notlike 'Hay restauraciones*') {throw} }
[IO.File]::WriteAllText($journal,'')
$eco=Join-Path $folder 'eco-pendientes.txt'
Set-Content -LiteralPath $eco -Value 'prueba'
try {
    Remove-PulsoFiles -folder $folder -exe $file
    throw 'No se detecto el diario EcoQoS'
} catch { if ($_.Exception.Message -notlike 'Hay restauraciones*') {throw} }
[IO.File]::WriteAllText($eco,'')
Remove-PulsoFiles -folder $folder -exe $file -WhatIf
if (!(Test-Path -LiteralPath $file)){throw 'Fallo de vista previa'}
Remove-PulsoFiles -folder $folder -exe $file
if ((Test-Path -LiteralPath $file) -or (Test-Path -LiteralPath $journal) -or (Test-Path -LiteralPath $log) -or !(Test-Path -LiteralPath $other)){throw 'Fallo de limpieza'}
Write-Output 'Prueba aislada de archivos OK'
if (Test-Path -LiteralPath $eco){throw 'No se limpio el diario EcoQoS'}
if ((Test-Path -LiteralPath $profileFile) -or (Test-Path -LiteralPath "$profileFile.tmp")){throw 'No se limpio el perfil'}
