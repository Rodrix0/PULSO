param([switch]$Probar)
$ErrorActionPreference="Stop"
$oldCargo=$env:CARGO_HOME
$oldRustup=$env:RUSTUP_HOME
$oldPath=$env:Path
Push-Location $PSScriptRoot
try {
    if(Test-Path -LiteralPath "$PSScriptRoot\.tools\cargo\bin\cargo.exe"){
        $env:CARGO_HOME="$PSScriptRoot\.tools\cargo"
        $env:RUSTUP_HOME="$PSScriptRoot\.tools\rustup"
        $env:Path="$env:CARGO_HOME\bin;$env:Path"
    }
    cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw "Error al compilar." }
    if ($Probar) {
        cargo fmt --check
        if ($LASTEXITCODE -ne 0) { throw "Revisar formato." }
        cargo clippy --all-targets --locked -- -D warnings
        if ($LASTEXITCODE -ne 0) { throw "Revisar Clippy." }
        cargo test --release --locked
        if ($LASTEXITCODE -ne 0) { throw "Revisar pruebas." }
    }
} finally {
    Pop-Location
    $env:CARGO_HOME=$oldCargo
    $env:RUSTUP_HOME=$oldRustup
    $env:Path=$oldPath
}
