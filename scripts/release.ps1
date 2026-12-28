# Run in PowerShell 7 from a clean checkout after setup-dev.ps1.
[CmdletBinding()]
param(
    [ValidateSet("all", "windows", "android", "finish", "verify", "github")][string]$Part = "all",
    [switch]$Validate,
    [Alias("UnsignedCI")][switch]$Unsigned
)

$ErrorActionPreference = 'Stop'
Push-Location "$PSScriptRoot/.."
$previousRoot = $env:STRIGIS_RELEASE_ROOT
$previousTarget = $env:CARGO_TARGET_DIR
$previousFrontend = $env:STRIGIS_FRONTEND_SHA256
$previousArm = $env:STRIGIS_RELEASE_ARM64
$timer = [Diagnostics.Stopwatch]::StartNew()
try {
    . "$PSScriptRoot/environment.ps1"
    $mode = @()
    if ($Validate -and $Part -ne 'all') { throw 'Validation requires the complete release build' }
    if ($Unsigned -and $Part -eq 'github') { throw 'GitHub staging requires a signed release' }
    if ($Unsigned) {
        $mode = @('--unsigned')
        $env:STRIGIS_RELEASE_ROOT = 'artifacts/unsigned'
    }
    function Invoke-StrigisBuild {
        $program = $args[0]
        $parameters = @($args | Select-Object -Skip 1)
        $step = [Diagnostics.Stopwatch]::StartNew()
        & $program @parameters
        if ($LASTEXITCODE) { throw "Release step failed: $($args[0]) ($LASTEXITCODE)" }
        Write-Host ("{0} {1} completed in {2:N1} s" -f $program, $parameters[0], $step.Elapsed.TotalSeconds)
    }
    function Clear-StrigisAndroidBuild {
        $other = Get-ChildItem src-tauri/gen/android/app/src/main/jniLibs -Filter '*.so' -Recurse -ErrorAction SilentlyContinue |
            Where-Object { $_.Directory.Name -ne 'arm64-v8a' }
        if ($other) { throw 'Move other generated ABI libraries out of jniLibs first' }
        Invoke-StrigisBuild ./src-tauri/gen/android/gradlew.bat -p src-tauri/gen/android :app:clean --console=plain
    }
    $version = (Get-Content release.json -Raw | ConvertFrom-Json).version
    Invoke-StrigisBuild python scripts/version.py
    if ($Validate) {
        Invoke-StrigisBuild python scripts/test_release.py
        Invoke-StrigisBuild python scripts/check-docs.py
        Invoke-StrigisBuild pnpm.cmd lint
        Invoke-StrigisBuild pnpm.cmd test
        Invoke-StrigisBuild cargo fmt --manifest-path src-tauri/Cargo.toml --check
        Invoke-StrigisBuild cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets '--' -D warnings
    }
    if ($Part -in 'all','windows','android') {
        Invoke-StrigisBuild python scripts/notices.py
        Invoke-StrigisBuild pnpm.cmd build
        $env:STRIGIS_FRONTEND_SHA256 = python scripts/frontend.py --record
        if ($LASTEXITCODE) { throw 'Cannot fingerprint the release frontend' }
        if ($Validate) { Invoke-StrigisBuild node scripts/test-app.ts }
        $frontend = 'src-tauri/tauri.prebuilt.conf.json'
    }
    if (!$env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR = "$PWD/src-tauri/target/distribution" }
    $env:CARGO_TARGET_DIR = [IO.Path]::GetFullPath($env:CARGO_TARGET_DIR, $PWD.Path)
    if ($Part -in 'all','windows') {
        Invoke-StrigisBuild pnpm.cmd tauri build --ci --no-bundle --config src-tauri/tauri.portable.conf.json --config $frontend
        Invoke-StrigisBuild python scripts/distribute.py portable
        Invoke-StrigisBuild pnpm.cmd tauri build --ci --bundles nsis --config $frontend
        Invoke-StrigisBuild python scripts/distribute.py windows
    }
    if ($Part -in 'all','android') {
        Clear-StrigisAndroidBuild
        $env:STRIGIS_RELEASE_ARM64 = Join-Path $env:CARGO_TARGET_DIR 'aarch64-linux-android/release/libstrigis_reader_lib.so'
        Invoke-StrigisBuild pnpm.cmd tauri android build --target aarch64 --apk --aab --config $frontend
        $env:STRIGIS_RELEASE_ARM64 = $previousArm
        if ($Validate) {
            # Tauri has now generated the Gradle includes, even on a fresh checkout.
            ./src-tauri/gen/android/gradlew.bat -p src-tauri/gen/android :app:dependencies --offline --configuration universalReleaseRuntimeClasspath --console=plain *> .tools/gradle-deps.log
            if ($LASTEXITCODE) { throw 'Gradle resolution failed. See .tools/gradle-deps.log' }
            Invoke-StrigisBuild python scripts/inventory.py --check-local
        }
        Invoke-StrigisBuild python scripts/distribute.py android @mode
    }
    if ($Part -in 'all','windows','android') { Invoke-StrigisBuild python scripts/frontend.py }
    if ($Part -in 'all','windows','finish','verify','github') {
        $releaseRoot = $env:STRIGIS_RELEASE_ROOT ?? 'artifacts'
        $installer = Get-Item -LiteralPath "$releaseRoot/$version/Strigis-Reader-$version-windows-x64-setup.exe"
        if ($installer.VersionInfo.ProductVersion -ne $version -or
            $installer.VersionInfo.FileVersion -ne $version -or
            $installer.VersionInfo.ProductName -ne 'Strigis Reader') { throw 'Installer identity mismatch' }
    }
    if ($Part -in 'all','finish') {
        Invoke-StrigisBuild python scripts/distribute.py finish @mode
    }
    if ($Part -eq 'github') {
        Invoke-StrigisBuild python scripts/distribute.py github
    } elseif ($Part -eq 'verify' -or $Validate) {
        Invoke-StrigisBuild python scripts/distribute.py verify @mode
    }
    Invoke-StrigisBuild git diff --exit-code -- pnpm-lock.yaml src-tauri/Cargo.lock
    Write-Host ("Release {0} completed in {1:N1} s" -f $Part, $timer.Elapsed.TotalSeconds)
} finally {
    $env:STRIGIS_RELEASE_ROOT = $previousRoot
    $env:CARGO_TARGET_DIR = $previousTarget
    $env:STRIGIS_FRONTEND_SHA256 = $previousFrontend
    $env:STRIGIS_RELEASE_ARM64 = $previousArm
    Pop-Location
}
