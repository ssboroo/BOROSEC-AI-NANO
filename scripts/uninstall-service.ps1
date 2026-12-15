$ErrorActionPreference = "Stop"
$name = "BOROSEC-AI-NANO"
$svc = Get-Service -Name $name -ErrorAction SilentlyContinue
if (-not $svc) { Write-Host "Service is not installed."; exit 0 }
if ($svc.Status -ne "Stopped") {
    Stop-Service -Name $name -Force
    $svc.WaitForStatus("Stopped", [TimeSpan]::FromSeconds(20))
}
& sc.exe delete $name
if ($LASTEXITCODE -ne 0) { throw "sc.exe delete failed: $LASTEXITCODE" }
Write-Host "BOROSEC service removed."
