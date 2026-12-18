$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force -Path 'outputs' | Out-Null
cargo build --release --locked
if ($LASTEXITCODE -ne 0) { throw "cargo build failed with exit code $LASTEXITCODE" }
Copy-Item -Force 'target/release/bloxxia-strap.exe' 'outputs/bloxxia-strap.exe'
python tools/release_check.py outputs/bloxxia-strap.exe
if ($LASTEXITCODE -ne 0) { throw "release check failed with exit code $LASTEXITCODE" }
$nsis = Get-Command makensis -ErrorAction SilentlyContinue
if ($nsis) {
    makensis installer/bloxxia-strap.nsi
    if ($LASTEXITCODE -ne 0) { throw "NSIS installer build failed with exit code $LASTEXITCODE" }
} else {
    Write-Warning 'NSIS was not found. The executable is built, but the installer was not packaged.'
}
Write-Host 'Build complete. See outputs/.'
