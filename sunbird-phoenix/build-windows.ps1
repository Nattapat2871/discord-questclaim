# Builds the quest-claim Sunbird plugin on Windows, and with -Install sends it
# to a Discord Phoenix that is running through Sunbird.
#
#   .\build-windows.ps1            # build only
#   .\build-windows.ps1 -Install   # build, then install without a restart
#
# Needs rustup and git. Uses the GNU toolchain so no Visual Studio is needed.

param(
   [switch]$Install,
   [string]$WorkDir = "$env:USERPROFILE\sunbird-build"
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$toolchain = 'nightly-2026-11-20-x86_64-pc-windows-gnu'
$binaryen = 'version_132'

function Step($text) { Write-Host "==> $text" -ForegroundColor Cyan }

# 1. Sunbird's source, which holds the SDK and plugin-pack.
if (-not (Test-Path "$WorkDir\plugins\Cargo.toml")) {
   Step "Cloning Sunbird into $WorkDir"
   git clone --depth 1 https://github.com/sunbird-tools/sunbird.git $WorkDir
   if ($LASTEXITCODE -ne 0) { throw 'git clone failed' }
}

# 2. This plugin's source, and its place in the plugins workspace.
Step 'Copying the plugin source'
$dest = "$WorkDir\plugins\quest-claim"
New-Item -ItemType Directory -Force "$dest\src" | Out-Null
Copy-Item "$here\quest-claim\Cargo.toml" "$dest\Cargo.toml" -Force
Copy-Item "$here\quest-claim\src\lib.rs" "$dest\src\lib.rs" -Force
$manifest = "$WorkDir\plugins\Cargo.toml"
$members = [IO.File]::ReadAllText($manifest)
if ($members -notmatch '"quest-claim"') {
   $members = $members -replace '(?m)^  "questify",', "  `"quest-claim`",`n  `"questify`","
   [IO.File]::WriteAllText($manifest, $members)
}

# 3. The GNU toolchain, for the plugins folder only.
Step "Installing $toolchain"
cmd /c "rustup toolchain install $toolchain --profile minimal -c rust-src -t wasm32-unknown-unknown 2>&1" | Out-Null
Push-Location "$WorkDir\plugins"
cmd /c "rustup override set $toolchain 2>&1" | Out-Null
Pop-Location

# 4. wasm-opt from binaryen.
$wasmOpt = "$WorkDir\binaryen-$binaryen\bin\wasm-opt.exe"
if (-not (Test-Path $wasmOpt)) {
   Step 'Downloading binaryen (wasm-opt)'
   $archive = "$WorkDir\binaryen.tar.gz"
   Invoke-WebRequest -UseBasicParsing "https://github.com/WebAssembly/binaryen/releases/download/$binaryen/binaryen-$binaryen-x86_64-windows.tar.gz" -OutFile $archive
   tar -xzf $archive -C $WorkDir
}

# 5. Build. A broken MinGW/WinLibs gcc on PATH would be picked over Rust's own
#    linker, so it stays off PATH for the build.
Step 'Building'
$env:PATH = ($env:PATH -split ';' | Where-Object { $_ -notmatch 'WinLibs|mingw' }) -join ';'
$env:RUSTUP_TOOLCHAIN = $toolchain
$env:WASM_OPT = $wasmOpt
$out = "$WorkDir\out"
New-Item -ItemType Directory -Force $out | Out-Null
Push-Location $WorkDir
$log = cmd /c "cargo run -q --release -p plugin-pack -- plugins/quest-claim --out $out 2>&1"
$code = $LASTEXITCODE
Pop-Location
if ($code -ne 0) { $log | Select-Object -Last 40; throw 'build failed' }
$wasm = "$out\quest-claim.wasm"
Write-Host "Built $wasm ($((Get-Item $wasm).Length) bytes)" -ForegroundColor Green

if (-not $Install) { return }

# 6. Install through Sunbird's local debug shell.
Step 'Installing into Discord through Sunbird'
$tokenFile = "$env:LOCALAPPDATA\Discord\phoenix\sunbird\debug-shell-token"
if (-not (Test-Path $tokenFile)) { throw 'No Sunbird debug shell token: open Discord through Sunbird first' }
$headers = @{ 'X-Sunbird-Token' = (Get-Content $tokenFile -Raw).Trim() }
$reply = Invoke-WebRequest -UseBasicParsing -Method Put 'http://127.0.0.1:4242/plugins/quest-claim' `
   -Headers $headers -Body ([IO.File]::ReadAllBytes($wasm)) -ContentType 'application/wasm'
Write-Host $reply.Content
Start-Sleep 4
$lines = (Invoke-WebRequest -UseBasicParsing 'http://127.0.0.1:4242/logs' -Headers $headers).Content -split "`n"
$lines | Select-String 'quest-claim' | Select-Object -Last 10 | ForEach-Object { $_.Line }
