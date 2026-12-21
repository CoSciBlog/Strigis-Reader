# Local Windows signing only. Never run this script on untrusted checkouts or in CI.
[CmdletBinding(DefaultParameterSetName='Sign')]
param(
    [Parameter(Mandatory, ParameterSetName='Setup')][switch]$Initialize,
    [Parameter(Mandatory, ParameterSetName='Sign')][string]$InputApk,
    [Parameter(Mandatory, ParameterSetName='Sign')][string]$OutputApk
)
$ErrorActionPreference = 'Stop'
if (!$IsWindows -or $env:CI) { throw 'Signing requires a local Windows session.' }
. "$PSScriptRoot/environment.ps1"
$folder = Join-Path $env:USERPROFILE '.strigis-reader-signing'
$store = Join-Path $folder 'release.p12'
$passwordFile = Join-Path $folder 'password.dpapi'
$pin = Join-Path $PSScriptRoot 'android-cert.sha256'
$keyAlias = 'strigis-reader'
$java = Join-Path $env:JAVA_HOME 'bin/java.exe'
$tool = Join-Path $env:JAVA_HOME 'bin/keytool.exe'
$signer = Join-Path $env:ANDROID_HOME 'build-tools/37.0.0/lib/apksigner.jar'

if ($Initialize) {
    if ((Test-Path $pin) -or (Test-Path $folder)) { throw 'Signing identity already configured. Restore the original key.' }
    $dir = New-Item -ItemType Directory -Path $folder
    $acl = Get-Acl -LiteralPath $dir.FullName
    $acl.SetAccessRuleProtection($true, $false)
    $owner = [Security.Principal.WindowsIdentity]::GetCurrent().User
    $acl.AddAccessRule([Security.AccessControl.FileSystemAccessRule]::new(
        $owner, 'FullControl', 'ContainerInherit,ObjectInherit', 'None', 'Allow'))
    Set-Acl -LiteralPath $dir.FullName -AclObject $acl
    $secret = [Convert]::ToHexString([Security.Cryptography.RandomNumberGenerator]::GetBytes(32))
    ConvertTo-SecureString $secret -AsPlainText -Force | ConvertFrom-SecureString |
        Set-Content -LiteralPath $passwordFile -NoNewline
    $start = [Diagnostics.ProcessStartInfo]::new($tool)
    $start.UseShellExecute = $false
    $start.Environment['STRIGIS_STORE_PASS'] = $secret
    foreach ($arg in @('-genkeypair','-keystore',$store,'-storetype','PKCS12','-alias',$keyAlias,
        '-keyalg','RSA','-keysize','4096','-sigalg','SHA256withRSA','-validity','18263',
        '-dname','CN=Strigis Reader, O=CoSciBlog','-storepass:env','STRIGIS_STORE_PASS')) {
        $start.ArgumentList.Add($arg)
    }
    $process = [Diagnostics.Process]::Start($start)
    $process.WaitForExit()
    if ($process.ExitCode) { throw 'Key generation failed.' }
    $cert = [Security.Cryptography.X509Certificates.X509Certificate2]::new($store, $secret,
        [Security.Cryptography.X509Certificates.X509KeyStorageFlags]::EphemeralKeySet)
    $cert.GetCertHashString('SHA256').ToLowerInvariant() | Out-File -LiteralPath $pin -NoClobber -Encoding ascii
    Write-Output "Certificate expires $($cert.NotAfter.ToString('yyyy-MM-dd'))"
    return
}

$secret = Get-Content -LiteralPath $passwordFile -Raw | ConvertTo-SecureString | ConvertFrom-SecureString -AsPlainText
$cert = [Security.Cryptography.X509Certificates.X509Certificate2]::new($store, $secret,
    [Security.Cryptography.X509Certificates.X509KeyStorageFlags]::EphemeralKeySet)
if ($cert.GetCertHashString('SHA256') -ne (Get-Content -LiteralPath $pin -Raw).Trim()) {
    throw 'Signing certificate mismatch.'
}
$secret | & $java -jar $signer sign --ks $store --ks-key-alias $keyAlias --ks-pass stdin --v4-signing-enabled false --out $OutputApk $InputApk
if ($LASTEXITCODE) { throw 'APK signing failed.' }
