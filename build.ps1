$ErrorActionPreference = 'Stop'
cargo build --release
New-Item -ItemType Directory -Force -Path 'outputs' | Out-Null
Copy-Item -Force 'target/release/bloxxia-strap.exe' 'outputs/bloxxia-strap.exe'
Write-Host 'Built outputs/bloxxia-strap.exe'
