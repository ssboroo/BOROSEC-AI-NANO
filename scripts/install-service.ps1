# Run in elevated PowerShell. Installs the development service only.
param([string]$BinaryPath = (Join-Path $PSScriptRoot "..\agent\target\release\borosec-agent.exe"))
$ErrorActionPreference = "Stop"
$resolved = (Resolve-Path $BinaryPath).Path
$name = "BOROSEC-AI-NANO"
if (Get-Service -Name $name -ErrorAction SilentlyContinue) { throw "Service already exists; uninstall before replacing." }
$bin = '"' + $resolved + '" service'
& sc.exe create $name "binPath= $bin" "start= demand" "DisplayName= BOROSEC AI NANO Agent"
if ($LASTEXITCODE -ne 0) { throw "sc.exe create failed: $LASTEXITCODE" }
& sc.exe description $name "BOROSEC development alert-only filesystem behavior monitor"
if ($LASTEXITCODE -ne 0) { throw "sc.exe description failed: $LASTEXITCODE" }
Write-Host "Installed. Start manually with Start-Service BOROSEC-AI-NANO. This is not active endpoint protection."
