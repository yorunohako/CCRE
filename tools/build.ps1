# Run in a Visual Studio x64 Developer PowerShell with Rust MSVC on PATH.
[CmdletBinding()]
param([switch]$Test, [switch]$Offline)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$target = if ($env:CARGO_TARGET_DIR) { [IO.Path]::GetFullPath($env:CARGO_TARGET_DIR) } else { Join-Path $root 'target' }
$dest = Join-Path $root 'dist'
$obj = Join-Path $target 'bridge-obj'
$oldFlags = $env:CARGO_ENCODED_RUSTFLAGS
$oldTarget = $env:CARGO_TARGET_DIR
Push-Location -LiteralPath $root
try {
    if ((rustc -vV) -notcontains 'host: x86_64-pc-windows-msvc') { throw 'Use the x86_64-pc-windows-msvc Rust toolchain.' }
    $env:CARGO_TARGET_DIR = $target
    $flags = @()
    if ($oldFlags) { $flags += $oldFlags.Split([char]31) }
    elseif ($env:RUSTFLAGS) { $flags += $env:RUSTFLAGS.Split(' ',[StringSplitOptions]::RemoveEmptyEntries) }
    $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
    $sysroot = rustc --print sysroot
    foreach ($item in @(@($HOME,'home'), @($root,'ccre'), @($target,'target'), @($cargoHome,'cargo'), @($sysroot,'rust'))) {
        $path = [IO.Path]::GetFullPath($item[0])
        $flags += "--remap-path-prefix=$path=$($item[1])"
        $flags += "--remap-path-prefix=$($path.Replace('\','/'))=$($item[1])"
    }
    $env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]31
    $opts = @('--locked','--release')
    if ($Offline) { $opts += '--offline' }
    if ($Test) {
        & cargo test @opts
        if ($LASTEXITCODE) { throw 'Rust tests failed.' }
        & node --test tests/solver.test.mjs
        if ($LASTEXITCODE) { throw 'Photo adaptation tests failed.' }
    }
    & cargo build @opts --bin CCRE
    if ($LASTEXITCODE) { throw 'Rust build failed.' }
    $null = New-Item -ItemType Directory -Force -Path $dest,$obj
    & cl /nologo /std:c11 /LD /W3 /O2 /MT /utf-8 /Fo"$obj/" /Fe"$dest/ccre-snapshot.dll" bridge/snapshot.c bridge/live.c /link /IMPLIB:"$obj/ccre-snapshot.lib" /INCREMENTAL:NO
    if ($LASTEXITCODE) { throw 'Snapshot bridge build failed.' }
    & cl /nologo /std:c11 /W3 /O2 /MT /utf-8 /Fo"$obj/" /Fe"$dest/ccre-preview.exe" bridge/preview.c /link /INCREMENTAL:NO
    if ($LASTEXITCODE) { throw 'Preview bridge build failed.' }
    Copy-Item -LiteralPath "$target/release/CCRE.exe","$root/bridge/ccre.lua" -Destination $dest -Force
    foreach ($file in @('bridge/COPYING.txt','THIRD_PARTY.md','docs/NOTICE.txt')) {
        if (Test-Path -LiteralPath $file) { Copy-Item -LiteralPath $file -Destination $dest -Force }
    }
    if (Test-Path -LiteralPath 'docs') {
        Get-ChildItem -LiteralPath 'docs' -File -Filter '*.pdf' | Copy-Item -Destination $dest -Force
    }
    if (Test-Path -LiteralPath 'licenses') {
        $null = New-Item -ItemType Directory -Force -Path "$dest/licenses"
        Get-ChildItem -LiteralPath 'licenses' -File | Copy-Item -Destination "$dest/licenses" -Force
    }
    Get-ChildItem -LiteralPath $dest -File | Select-Object Name,Length
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $oldFlags
    $env:CARGO_TARGET_DIR = $oldTarget
    Pop-Location
}
