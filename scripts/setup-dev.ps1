# Run from PowerShell on x64 Windows. Dot-source environment.ps1 in new sessions.
[CmdletBinding()]
param([switch]$DesktopOnly)
$ErrorActionPreference = 'Stop'
Push-Location "$PSScriptRoot/.."
try {
    . "$PSScriptRoot/node.ps1"
    . "$PSScriptRoot/environment.ps1"
    $manager = (Get-Content package.json -Raw | ConvertFrom-Json).packageManager
    if (!(Get-Command pnpm.cmd -ErrorAction SilentlyContinue) -or "pnpm@$(pnpm.cmd --version)" -ne $manager) {
        npm.cmd install --prefix .tools/pnpm --global --ignore-scripts --no-fund $manager
        if ($LASTEXITCODE) { throw 'Local pnpm installation failed' }
        . "$PSScriptRoot/environment.ps1"
    }
    pnpm.cmd install --frozen-lockfile --ignore-scripts
    if ($LASTEXITCODE) { throw 'pnpm installation failed' }
    if (!(Get-Command rustup -ErrorAction SilentlyContinue)) { throw 'Install rustup with MSVC per docs/BUILD.md' }
    if (!$DesktopOnly) {
        rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
        if ($LASTEXITCODE) { throw 'Rust target installation failed' }
    }
    cargo fetch --locked --manifest-path src-tauri/Cargo.toml
    if ($LASTEXITCODE) { throw 'Could not fetch Rust dependencies' }
    & "$PSScriptRoot/check-environment.ps1" -DesktopOnly:$DesktopOnly
} finally {
    Pop-Location
}
