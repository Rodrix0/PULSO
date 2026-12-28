[CmdletBinding(SupportsShouldProcess)]
param()
function Assert-PulsoRestored([string]$folder) {
if ((Test-Path -LiteralPath $folder) -and ((Get-Item -LiteralPath $folder -Force).Attributes -band [IO.FileAttributes]::ReparsePoint)) {
    throw "No se borraran datos a traves de enlaces."
}
$journal=Join-Path $folder 'pendientes.txt'
if ((Test-Path -LiteralPath $journal) -and (Get-Item -LiteralPath $journal).Length -gt 0) {
    throw "Hay restauraciones pendientes. Abri PULSO, espera la recuperacion y usa Salir."
}
}
function Remove-PulsoFiles {
[CmdletBinding(SupportsShouldProcess)]
param([string]$folder,[string]$exe)
Assert-PulsoRestored $folder
foreach($name in 'pendientes.txt','pendientes.txt.tmp','permitidas.txt','permitidas.txt.tmp','acciones.log','anterior.log') {
    $item=Join-Path $folder $name
    if ((Test-Path -LiteralPath $item -PathType Leaf) -and $PSCmdlet.ShouldProcess($item,"Borrar datos de PULSO")){
        Remove-Item -LiteralPath $item
    }
}
if ((Test-Path -LiteralPath $folder -PathType Container) -and !(Get-ChildItem -LiteralPath $folder -Force) -and $PSCmdlet.ShouldProcess($folder,"Quitar carpeta vacia")) {
    [IO.Directory]::Delete($folder,$false)
}
if ((Test-Path -LiteralPath $exe -PathType Leaf) -and $PSCmdlet.ShouldProcess($exe,"Borrar ejecutable de PULSO")){
    Remove-Item -LiteralPath $exe
}
}

# Al importar las funciones para pruebas no se accede al registro ni al perfil.
if ($MyInvocation.InvocationName -eq '.') {return}
$ErrorActionPreference="Stop"
if (Get-Process -Name pulso -ErrorAction SilentlyContinue) {
    throw "Usa Salir desde la bandeja de PULSO y volve a ejecutar este archivo."
}
$folder=Join-Path $env:LOCALAPPDATA 'PULSO'
Assert-PulsoRestored $folder
$exe=Join-Path $PSScriptRoot 'pulso.exe'
if (!(Test-Path -LiteralPath $exe -PathType Leaf)) {$exe=Join-Path $PSScriptRoot 'target\release\pulso.exe'}
$key="HKCU:\Software\Microsoft\Windows\CurrentVersion\Run"
$value=[Microsoft.Win32.Registry]::GetValue("HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run","PULSO",$null)
if ($value -and $value -ne ('"'+$exe+'" --tray')) {
    throw "El inicio corresponde a otra ruta. Quita el inicio en esa copia de PULSO."
}
if ($value -and $PSCmdlet.ShouldProcess("HKCU Run PULSO","Quitar inicio")) {
    Remove-ItemProperty -LiteralPath $key -Name PULSO
}
Remove-PulsoFiles -folder $folder -exe $exe -WhatIf:$WhatIfPreference
"Se conservan los documentos, este script, los CSV y cualquier archivo ajeno a PULSO."
