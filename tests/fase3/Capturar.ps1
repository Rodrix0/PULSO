# Con autorización interactiva. Se eleva solo PresentMon firmado, por tiempo limitado.
param([ValidateRange(1,3)][int]$DesdeRonda=1)
$ErrorActionPreference='Stop'
$root=Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$pm=Join-Path $root '.tools\fase3\PresentMon-2.6.1-x64.exe'
if ((Get-FileHash -LiteralPath $pm).Hash -ne '809c339627136cb618b1c702a330045614d90bed42a9a4c74f0d817d8142845a') {throw 'PresentMon inesperado'}
$sig=Get-AuthenticodeSignature -LiteralPath $pm
if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notlike 'CN=Intel Corporation,*'){throw 'Firma'}
$game=@(Get-Process -Name 'Spider-Man2')
if ($game.Count -ne 1 -or $game[0].MainWindowHandle -eq 0) {throw 'Seleccionar una sola partida de Spider-Man 2'}
if (Get-Process pulso -ErrorAction SilentlyContinue){throw 'Existe otra instancia de PULSO'}
Add-Type -AssemblyName System.Windows.Forms
if([Windows.Forms.SystemInformation]::PowerStatus.PowerLineStatus -ne 'Online'){throw 'Conectar a corriente'}
$code='SM2-'+(Get-Date -Format 'yyyyMMdd-HHmmss')
$target=Join-Path $root "mediciones\Fase3_1\$code"
$null=New-Item -Path $target -ItemType Directory
$idGame=$game[0].Id
Write-Output "$code juego $idGame"
$duration=820-210*($DesdeRonda-1)
$argsPM="--session_name PULSO$code --process_id $idGame --no_track_input --v2_metrics --qpc_time --timed $duration --terminate_after_timed --terminate_on_proc_exit --no_console_stats --output_file ""$target\cuadros.csv"""
$pmProc=Start-Process -FilePath $pm -Verb RunAs -WindowStyle Hidden -WorkingDirectory (Split-Path -Parent $pm) -ArgumentList $argsPM -PassThru
Write-Output "PresentMon $($pmProc.Id)"
$env:PYTHONUTF8='1'
python -B -u "$PSScriptRoot\serie.py" $idGame $code $DesdeRonda
if ($LASTEXITCODE) {throw 'Serie interrumpida. La captura tiene salida propia temporizada.'}
Write-Output "Serie completa. Esperando cierre del CSV."
if(!$pmProc.WaitForExit(165000)){throw 'Falta comprobar el final del CSV'}
Get-Date -Format o
