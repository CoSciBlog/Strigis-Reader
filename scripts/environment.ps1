# Process-only defaults. Use an existing supported JDK, preferring 25.
if (!$env:ANDROID_HOME) {
    $env:ANDROID_HOME = if ($env:ANDROID_SDK_ROOT) { $env:ANDROID_SDK_ROOT } else { "$env:USERPROFILE\AppData\Local\Android\Sdk" }
}
if (!$env:NDK_HOME) { $env:NDK_HOME = "$env:ANDROID_HOME\ndk\29.0.14206865" }
$jdks = @($env:JAVA_HOME, "$env:ProgramFiles\OpenJDK\jdk-25", "$env:ProgramFiles\Android\Android Studio\jbr")
foreach ($jdk in $jdks) {
    if ($jdk -and (Test-Path "$jdk/release") -and (Select-String '^JAVA_VERSION="(17|21|25)[."]' -Quiet -Path "$jdk/release")) {
        $env:JAVA_HOME = $jdk
        break
    }
}
foreach ($dir in @("$env:ANDROID_HOME\platform-tools", "$env:JAVA_HOME\bin", "$PSScriptRoot\..\.tools\pnpm", "$PSScriptRoot\..\.tools\node-v$((Get-Content "$PSScriptRoot/../.node-version").Trim())-win-x64")) {
    if ((Test-Path $dir) -and ($env:Path -split ';' -notcontains $dir)) { $env:Path = "$dir;$env:Path" }
}
