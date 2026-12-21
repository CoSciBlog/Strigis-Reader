# Dot-source to select the project Node runtime in this process only.
$nodeVersion = (Get-Content "$PSScriptRoot/../.node-version").Trim()
$tools = Join-Path $PSScriptRoot '../.tools'
$nodeDir = Join-Path $tools "node-v$nodeVersion-win-x64"
if (!(Test-Path "$nodeDir/node.exe") -and (!(Get-Command node -ErrorAction SilentlyContinue) -or (node -v) -ne "v$nodeVersion")) {
    New-Item -ItemType Directory -Force -Path $tools | Out-Null
    $archive = "$tools/node.zip"
    Invoke-WebRequest "https://nodejs.org/dist/v$nodeVersion/node-v$nodeVersion-win-x64.zip" -OutFile $archive
    if ((Get-FileHash $archive).Hash -ne 'd2547f11d5f9b9d227c73ae32ce7c47ea9acfdf1fe77421268909c5e0c37de1e') {
        throw 'Unexpected Node archive checksum'
    }
    tar -xf $archive -C $tools
    if ($LASTEXITCODE) { throw 'Node extraction failed' }
}
if ((Test-Path "$nodeDir/node.exe") -and ($env:Path -split ';' -notcontains $nodeDir)) {
    $env:Path = "$nodeDir;$env:Path"
}
