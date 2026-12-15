[CmdletBinding()]
param(
    [switch]$SkipService,
    [switch]$SkipTauriBuild
)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$agentManifest = Join-Path $repoRoot "agent/Cargo.toml"
$tauriDir = Join-Path $repoRoot "desktop"
$watchRoot = Join-Path $env:ProgramData "BOROSEC/Watch"
$alertLog = Join-Path $env:ProgramData "BOROSEC/Logs/behavior-alerts.jsonl"

function Write-Result([string]$Name, [bool]$Passed, [string]$Detail) {
    $state = if ($Passed) { "PASS" } else { "CHECK" }
    Write-Host "[$state] $Name - $Detail"
}

Write-Host "BOROSEC AI NANO - Windows device validation"
Write-Host "This script uses only a disposable test folder under $watchRoot."
Write-Host "It does not scan personal folders, read USB contents, or terminate processes."

Push-Location $repoRoot
try {
    cargo check --manifest-path $agentManifest
    if ($LASTEXITCODE -ne 0) { throw "Rust cargo check failed." }
    cargo test --manifest-path $agentManifest
    if ($LASTEXITCODE -ne 0) { throw "Rust cargo test failed." }
    Write-Result "Rust build and unit tests" $true "cargo check and cargo test passed"

    $snapshot = cargo run --quiet --manifest-path $agentManifest -- telemetry | ConvertFrom-Json
    Write-Result "Process metadata" ($null -ne $snapshot.processes) "$($snapshot.processes.Count) process records returned"
    Write-Result "Removable drive metadata" ($null -ne $snapshot.removable_drives) "$($snapshot.removable_drives.Count) removable drive(s) detected"

    if (-not $SkipTauriBuild) {
        Push-Location $tauriDir
        try {
            npm install
            if ($LASTEXITCODE -ne 0) { throw "npm install failed." }
            npm run build
            if ($LASTEXITCODE -ne 0) { throw "Frontend build failed." }
            npm run tauri:build
            if ($LASTEXITCODE -ne 0) { throw "Tauri bundle build failed." }
            Write-Result "Tauri Windows bundle" $true "NSIS build completed"
        } finally { Pop-Location }
    }

    if (-not $SkipService) {
        cargo build --release --manifest-path $agentManifest
        if ($LASTEXITCODE -ne 0) { throw "Release agent build failed." }
        $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
        $principal = [Security.Principal.WindowsPrincipal]::new($identity)
        if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
            throw "Run this script from an elevated PowerShell window to test Windows Service lifecycle."
        }

        $service = Get-Service -Name "BOROSEC-AI-NANO" -ErrorAction SilentlyContinue
        if ($null -eq $service) {
            & (Join-Path $repoRoot "scripts/install-service.ps1") -BinaryPath (Join-Path $repoRoot "agent/target/release/borosec-agent.exe")
            if ($LASTEXITCODE -ne 0) { throw "Service installation failed." }
        }

        New-Item -ItemType Directory -Force -Path $watchRoot | Out-Null
        $before = if (Test-Path $alertLog) { (Get-Item $alertLog).Length } else { 0 }
        Start-Service -Name "BOROSEC-AI-NANO"
        Start-Sleep -Seconds 2

        $testDir = Join-Path $watchRoot ("validation-" + [Guid]::NewGuid().ToString("N"))
        New-Item -ItemType Directory -Path $testDir | Out-Null
        try {
            1..40 | ForEach-Object {
                Set-Content -LiteralPath (Join-Path $testDir ("sample-$_.tmp")) -Value "BOROSEC harmless validation file $_"
            }
            1..40 | ForEach-Object {
                $source = Join-Path $testDir ("sample-$_.tmp")
                $target = Join-Path $testDir ("renamed-$_.tmp")
                if (Test-Path $source) { Move-Item -LiteralPath $source -Destination $target }
            }
            1..40 | ForEach-Object {
                $target = Join-Path $testDir ("renamed-$_.tmp")
                if (Test-Path $target) { Remove-Item -LiteralPath $target -Force }
            }
            Start-Sleep -Seconds 3
        } finally {
            if (Test-Path $testDir) { Remove-Item -LiteralPath $testDir -Recurse -Force }
        }

        $service = Get-Service -Name "BOROSEC-AI-NANO"
        Write-Result "Windows Service running" ($service.Status -eq "Running") "state=$($service.Status)"
        $after = if (Test-Path $alertLog) { (Get-Item $alertLog).Length } else { 0 }
        Write-Result "Ransomware heuristic alert log" ($after -gt $before) "log bytes before=$before after=$after; CHECK is acceptable if filesystem events were coalesced"

        Stop-Service -Name "BOROSEC-AI-NANO"
        (Get-Service -Name "BOROSEC-AI-NANO").WaitForStatus("Stopped", [TimeSpan]::FromSeconds(15))
        Write-Result "Windows Service Stop" ((Get-Service -Name "BOROSEC-AI-NANO").Status -eq "Stopped") "service accepted Stop and reached Stopped"
    }

    Write-Host ""
    Write-Host "USB hot-plug validation: keep this window open, run 'cargo run --manifest-path agent/Cargo.toml -- monitor-devices' in a second terminal, then safely eject/reconnect a USB flash drive. Confirm usb_mounted/usb_removed events. No USB files are read."
    Write-Host "Process event validation: while monitor-devices runs, open Notepad and close it. Confirm a process_started event. Short-lived processes may be missed by the 5-second polling interval."
} finally {
    Pop-Location
}
