$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force -Path 'outputs' | Out-Null
cargo test --locked
if ($LASTEXITCODE -ne 0) { throw "cargo test failed with exit code $LASTEXITCODE" }
cargo build --release --locked
if ($LASTEXITCODE -ne 0) { throw "cargo build failed with exit code $LASTEXITCODE" }
Copy-Item -Force 'target/release/bloxxia-strap.exe' 'outputs/bloxxia-strap.exe'
dotnet build 'ui/BloxxiaStrap.UI/BloxxiaStrap.UI.csproj' -c Release -warnaserror
if ($LASTEXITCODE -ne 0) { throw "C# settings UI build failed with exit code $LASTEXITCODE" }
dotnet publish 'ui/BloxxiaStrap.UI/BloxxiaStrap.UI.csproj' -c Release -r win-x64 --self-contained true -p:PublishSingleFile=true -p:IncludeNativeLibrariesForSelfExtract=true -warnaserror -o 'outputs/ui-publish'
if ($LASTEXITCODE -ne 0) { throw "C# settings UI publish failed with exit code $LASTEXITCODE" }
$uiExe = 'outputs/ui-publish/BloxxiaStrap.UI.exe'
if (-not (Test-Path $uiExe)) { throw 'C# settings executable was not produced.' }
Copy-Item -Force $uiExe 'outputs/BloxxiaStrap.UI.exe'
python tools/release_check.py outputs/bloxxia-strap.exe
if ($LASTEXITCODE -ne 0) { throw "release check failed with exit code $LASTEXITCODE" }
$nsis = Get-Command makensis.exe -ErrorAction SilentlyContinue
$nsisExe = if ($nsis) { $nsis.Source } else { $null }
if (-not $nsisExe) {
    $nsisCandidates = @()
    if (${env:ProgramFiles(x86)}) { $nsisCandidates += (Join-Path ${env:ProgramFiles(x86)} 'NSIS\makensis.exe') }
    if ($env:ProgramFiles) { $nsisCandidates += (Join-Path $env:ProgramFiles 'NSIS\makensis.exe') }
    if ($env:ChocolateyInstall) { $nsisCandidates += (Join-Path $env:ChocolateyInstall 'lib\nsis\tools\makensis.exe') }
    $nsisExe = $nsisCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1
}
if ($nsisExe) {
    & $nsisExe installer/bloxxia-strap.nsi
    if ($LASTEXITCODE -ne 0) { throw "NSIS installer build failed with exit code $LASTEXITCODE" }
    if (-not (Test-Path 'outputs/bloxxia-strap-setup.exe')) { throw 'NSIS completed without producing the installer.' }
} elseif ($env:GITHUB_ACTIONS -eq 'true') {
    throw 'NSIS is installed by CI but makensis.exe was not found.'
} else {
    Write-Warning 'NSIS was not found. The executable is built, but the installer was not packaged.'
}
Write-Host 'Build complete. See outputs/.'

