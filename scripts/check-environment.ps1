[CmdletBinding()]
param([switch]$DesktopOnly)
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot/environment.ps1"
$missing = [Collections.Generic.List[string]]::new()
function Test-StrigisRequirement($Name, $Ready) {
    if ($Ready) { Write-Output "OK  $Name" }
    else { $missing.Add($Name); Write-Warning "Missing or incompatible: $Name" }
}
Push-Location "$PSScriptRoot/.."
try {
    foreach ($tool in 'git','node','pnpm.cmd','rustup','rustc','cargo','cargo-clippy','rustfmt') {
        $found = Get-Command $tool -ErrorAction SilentlyContinue
        Test-StrigisRequirement $tool $found
        if ($found) { & $tool --version }
    }
    if (Get-Command gh -ErrorAction SilentlyContinue) { gh --version }
    if (Get-Command node -ErrorAction SilentlyContinue) {
        Test-StrigisRequirement 'Pinned Node LTS' ((node -v) -eq "v$((Get-Content .node-version).Trim())")
    }
    if (Get-Command pnpm.cmd -ErrorAction SilentlyContinue) {
        Test-StrigisRequirement 'Pinned pnpm' ("pnpm@$(pnpm.cmd -v)" -eq (Get-Content package.json -Raw | ConvertFrom-Json).packageManager)
    }
    Test-StrigisRequirement 'Tauri CLI' (Test-Path node_modules/.bin/tauri.cmd)
    if (Test-Path node_modules/.bin/tauri.cmd) { & ./node_modules/.bin/tauri.cmd -V }
    $vs = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
    Test-StrigisRequirement 'MSVC C++ x64' ((Test-Path $vs) -and (& $vs -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath))
    Test-StrigisRequirement 'Windows SDK' (Test-Path "${env:ProgramFiles(x86)}/Windows Kits/10/Lib/*/um/x64/kernel32.lib")
    Test-StrigisRequirement 'WebView2 runtime' ((Test-Path "${env:ProgramFiles(x86)}/Microsoft/EdgeWebView/Application/*/msedgewebview2.exe") -or (Test-Path "$env:LOCALAPPDATA/Microsoft/EdgeWebView/Application/*/msedgewebview2.exe"))
    if (Get-Command rustc -ErrorAction SilentlyContinue) {
        Test-StrigisRequirement 'Rust MSVC >= 1.92' (((rustc -vV) -match 'host: x86_64-pc-windows-msvc') -and ([version]((rustc -V) -split ' ')[1] -ge [version]'1.92.0'))
    }
    if (!$DesktopOnly) {
        Test-StrigisRequirement 'JDK 17, 21 or 25' ((Test-Path "$env:JAVA_HOME/bin/javac.exe") -and (Select-String '^JAVA_VERSION="(17|21|25)[."]' -Quiet -Path "$env:JAVA_HOME/release"))
        Test-StrigisRequirement 'SDK platform 37' (Test-Path "$env:ANDROID_HOME/platforms/android-37*/android.jar")
        Test-StrigisRequirement 'Build Tools 37' (Test-Path "$env:ANDROID_HOME/build-tools/37.0.0/aapt2.exe")
        Test-StrigisRequirement 'Platform Tools' (Test-Path "$env:ANDROID_HOME/platform-tools/adb.exe")
        Test-StrigisRequirement 'Android NDK' (Test-Path "$env:NDK_HOME/toolchains/llvm/prebuilt/windows-x86_64/bin/clang.exe")
        Test-StrigisRequirement 'Gradle wrapper' ((Test-Path src-tauri/gen/android/gradlew.bat) -and (Get-FileHash src-tauri/gen/android/gradle/wrapper/gradle-wrapper.jar).Hash -eq '621008afc4f5d59357fcf06ffa644dd5aade5e091bdc363742710445f73cdaf8')
        if (Get-Command rustup -ErrorAction SilentlyContinue) {
            $targets = rustup target list --installed
            foreach ($target in 'aarch64-linux-android','armv7-linux-androideabi','i686-linux-android','x86_64-linux-android') {
                Test-StrigisRequirement $target ($targets -contains $target)
            }
        }
    }
    if ($missing.Count) { throw "See docs/BUILD.md. Required: $($missing -join ', ')" }
} finally {
    Pop-Location
}
