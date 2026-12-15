# Read-only prerequisite check. Does not install software or change system settings.
$ErrorActionPreference = "Continue"
Write-Host "BOROSEC AI NANO — Windows prerequisite check" -ForegroundColor Cyan

$checks = @(
    @{ Name = "Windows"; Value = [System.Environment]::OSVersion.VersionString },
    @{ Name = "PowerShell"; Value = $PSVersionTable.PSVersion.ToString() }
)
foreach ($check in $checks) {
    Write-Host ("{0}: {1}" -f $check.Name, $check.Value)
}

foreach ($command in @("rustc", "cargo", "node", "npm", "tauri")) {
    $found = Get-Command $command -ErrorAction SilentlyContinue
    if ($found) { Write-Host ("FOUND {0}: {1}" -f $command, $found.Source) -ForegroundColor Green }
    else { Write-Host ("MISSING {0}" -f $command) -ForegroundColor Yellow }
}

foreach ($engine in @("yara-x", "yara", "clamscan", "clamdscan")) {
    $found = Get-Command $engine -ErrorAction SilentlyContinue
    if ($found) { Write-Host ("ENGINE FOUND {0}: {1}" -f $engine, $found.Source) -ForegroundColor Green }
    else { Write-Host ("ENGINE NOT INSTALLED {0}" -f $engine) -ForegroundColor DarkYellow }
}

Write-Host "This script only checks availability. It does not claim protection is active."
