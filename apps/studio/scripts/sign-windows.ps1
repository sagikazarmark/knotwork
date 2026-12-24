# Opt-in on Windows with the SDK signtool and certificate already installed.
param([Parameter(Mandatory=$true)][string]$Path)
$ErrorActionPreference = 'Stop'
if (!$env:WINDOWS_CERT_SHA1 -or !$env:WINDOWS_TIMESTAMP_URL) {
    throw 'Set WINDOWS_CERT_SHA1 and WINDOWS_TIMESTAMP_URL; no certificate is supplied by Knotwork Studio.'
}
& signtool sign /sha1 $env:WINDOWS_CERT_SHA1 /fd SHA256 /tr $env:WINDOWS_TIMESTAMP_URL /td SHA256 $Path
if ($LASTEXITCODE -ne 0) { throw 'Signing failed' }
& signtool verify /pa /all /v $Path
if ($LASTEXITCODE -ne 0) { throw 'Signature verification failed' }
