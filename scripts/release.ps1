# Run in PowerShell 7 from a clean checkout after setup-dev.ps1.
[CmdletBinding()]
param([ValidateSet("all", "windows", "android", "finish", "verify")][string]$Part = "all", [switch]$UnsignedCI)

$ErrorActionPreference = 'Stop'
Push-Location "$PSScriptRoot/.."
$previousRoot = $env:STRIGIS_RELEASE_ROOT
try {
    . "$PSScriptRoot/environment.ps1"
    $mode = @()
    if ($UnsignedCI) {
        $mode = @('--unsigned-ci')
        $env:STRIGIS_RELEASE_ROOT = 'artifacts/ci'
    }
    function Invoke-StrigisBuild {
        $program = $args[0]
        $parameters = @($args | Select-Object -Skip 1)
        & $program @parameters
        if ($LASTEXITCODE) { throw "Release step failed: $($args[0]) ($LASTEXITCODE)" }
    }
    function Clear-StrigisAndroidBuild {
        $other = Get-ChildItem src-tauri/gen/android/app/src/main/jniLibs -Filter '*.so' -Recurse -ErrorAction SilentlyContinue |
            Where-Object { $_.Directory.Name -ne 'arm64-v8a' }
        if ($other) { throw 'Move other generated ABI libraries out of jniLibs first' }
        Invoke-StrigisBuild ./src-tauri/gen/android/gradlew.bat -p src-tauri/gen/android :app:clean --console=plain
    }
    $version = (Get-Content release.json -Raw | ConvertFrom-Json).version
    Invoke-StrigisBuild python scripts/version.py
    if (!$env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR = "$PWD/src-tauri/target/distribution" }
    if ($Part -in 'all','windows','android') {
        Invoke-StrigisBuild python scripts/notices.py
    }
    if ($Part -in 'all','windows') {
        Invoke-StrigisBuild pnpm.cmd tauri build --ci --no-bundle --config src-tauri/tauri.portable.conf.json
        Invoke-StrigisBuild python scripts/distribute.py portable
        Invoke-StrigisBuild pnpm.cmd tauri build --ci --bundles nsis
        Invoke-StrigisBuild python scripts/distribute.py windows
    }
    if ($Part -in 'all','android') {
        Clear-StrigisAndroidBuild
        Invoke-StrigisBuild pnpm.cmd tauri android build --target aarch64 --apk --aab
        Invoke-StrigisBuild python scripts/distribute.py android @mode
    }
    if ($Part -in 'all','windows','finish','verify') {
        $releaseRoot = $env:STRIGIS_RELEASE_ROOT ?? 'artifacts'
        $installer = Get-Item -LiteralPath "$releaseRoot/$version/Strigis-Reader-$version-windows-x64-setup.exe"
        if ($installer.VersionInfo.ProductVersion -ne $version -or
            $installer.VersionInfo.FileVersion -ne $version -or
            $installer.VersionInfo.ProductName -ne 'Strigis Reader') { throw 'Installer identity mismatch' }
    }
    if ($Part -in 'all','finish') {
        Invoke-StrigisBuild python scripts/distribute.py finish @mode
    }
    if ($Part -eq 'verify') {
        Invoke-StrigisBuild python scripts/distribute.py verify @mode
    }
    Invoke-StrigisBuild git diff --exit-code -- pnpm-lock.yaml src-tauri/Cargo.lock
} finally {
    $env:STRIGIS_RELEASE_ROOT = $previousRoot
    Pop-Location
}
