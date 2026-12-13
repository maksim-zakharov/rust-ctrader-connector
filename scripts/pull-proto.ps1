# Обновляет vendored Spotware proto из upstream zip.
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$tmp = Join-Path $env:TEMP "openapi-proto-messages"
$zip = Join-Path $env:TEMP "openapi-proto-messages.zip"
$url = "https://github.com/spotware/openapi-proto-messages/archive/refs/heads/main.zip"

Write-Host "Downloading $url"
Invoke-WebRequest -Uri $url -OutFile $zip
if (Test-Path $tmp) { Remove-Item -Recurse -Force $tmp }
Expand-Archive -Path $zip -DestinationPath $tmp
$src = Get-ChildItem $tmp -Directory | Select-Object -First 1
Copy-Item (Join-Path $src.FullName "*.proto") (Join-Path $root "proto") -Force
Set-Content -Path (Join-Path $root "proto\PROTO_VERSION") -Value "spotware/openapi-proto-messages@main $(Get-Date -Format o)"
Write-Host "Proto updated in $($root)\proto"
