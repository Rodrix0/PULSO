# Solo admite un PID elegido por el usuario. -SoloSistema no inicia ETW.
param(
 [Parameter(Mandatory)][ValidateRange(1,2147483647)][int]$Juego,
 [ValidatePattern('^[A-Za-z0-9_-]{1,24}$')][string]$Escenario='B',
 [ValidateRange(10,120)][int]$Segundos=30,
 [ValidateRange(10,120)][int]$Pausa=15,
 [ValidateRange(1,3)][int]$Rondas=3,
 [ValidateRange(1,3)][int]$Desde=1,
 [ValidateRange(1,3)][int]$Modos=3,
 [ValidateRange(10,180)][int]$Preparacion=45,
 [switch]$SoloSistema,[switch]$SinSonido,[switch]$SoloEquipo,[switch]$Continuo
)
$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
$game=Get-Process -Id $Juego
if ($game.MainWindowHandle -eq 0){throw 'No hay una ventana de juego identificable'}
if (Get-Process pulso -ErrorAction SilentlyContinue){throw 'PULSO ya abierto'}
if ($Desde -gt $Rondas) {throw 'Orden de rondas'}
Add-Type -AssemblyName System.Windows.Forms
if([Windows.Forms.SystemInformation]::PowerStatus.PowerLineStatus -ne 'Online'){throw 'Se requiere corriente'}
$code=$Escenario+'-'+(Get-Date -Format 'yyyyMMdd-HHmmss')
$target=Join-Path $root "mediciones\Fase3_2\$code"
$null=New-Item -Path $target -ItemType Directory -Force
$pmid=0
$dur=$Preparacion+($Rondas-$Desde+1)*$Modos*($Segundos+$Pausa+2)+55
Write-Output "$code PID $Juego"
if (!$SoloSistema -and !$SoloEquipo) {
    $pm=Join-Path $root '.tools\fase3\PresentMon-2.6.1-x64.exe'
    if ((Get-FileHash -LiteralPath $pm).Hash -ne '809c339627136cb618b1c702a330045614d90bed42a9a4c74f0d817d8142845a'){throw 'PresentMon inesperado'}
    $sig=Get-AuthenticodeSignature -LiteralPath $pm
    if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notlike 'CN=Intel Corporation,*'){throw 'Firma'}
    $opt="--session_name PULSO$code --process_id $Juego --no_track_input --v2_metrics --qpc_time --timed $dur --terminate_after_timed --terminate_on_proc_exit --no_console_stats --output_file ""$target\cuadros.csv"""
    $trace=Start-Process -FilePath $pm -Verb RunAs -WindowStyle Hidden -WorkingDirectory (Split-Path -Parent $pm) -ArgumentList $opt -PassThru
    $pmid=$trace.Id
}
$env:PYTHONUTF8='1'
python -B -u "$PSScriptRoot\sesion.py" $Juego $code $pmid $Segundos $Pausa $Rondas $Desde $Modos $Preparacion ([int]$SinSonido.IsPresent) ([int]$SoloEquipo.IsPresent) ([int]$Continuo.IsPresent)
if ($LASTEXITCODE) {throw 'Revisar captura. La traza tiene cierre temporizado.'}
if ($pmid) {
    $fin = (Get-Date).AddSeconds($dur+10)
    while ((Get-Process -Id $pmid -ErrorAction SilentlyContinue) -and (Get-Date) -lt $fin) {
        Start-Sleep -Seconds 4
    }
    if(Get-Process -Id $pmid -ErrorAction SilentlyContinue){throw 'Esperar cierre del CSV de PresentMon'}
    if(!(Test-Path -LiteralPath (Join-Path $target 'cuadros.csv'))){Write-Warning 'Sin traza. Se conservaron los contadores disponibles.'}
}
Write-Output 'Captura terminada'
