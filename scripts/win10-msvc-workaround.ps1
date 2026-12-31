[CmdletBinding()]
param(
    [switch]$Check,
    [Parameter(ValueFromRemainingArguments = $true)]
    [string[]]$CargoArgs
)

$ErrorActionPreference = 'Stop'

$workspace = Split-Path -Parent $PSScriptRoot
$manifest = Join-Path $workspace 'Cargo.toml'

function Test-Windows10 {
    if ($env:OS -ne 'Windows_NT') {
        return $false
    }
    return ([Environment]::OSVersion.Version.Build -lt 22000)
}

function Test-ProfileOverride {
    if (-not (Test-Path -LiteralPath $manifest)) {
        return $false
    }

    $lines = Get-Content -LiteralPath $manifest
    for ($i = 0; $i -lt $lines.Count; $i++) {
        if ($lines[$i].Trim() -eq '[profile.dev.package."*"]') {
            for ($j = $i + 1; $j -lt $lines.Count; $j++) {
                $line = $lines[$j].Trim()
                if ($line -eq 'debug = 0') {
                    return $true
                }
                if ($line.StartsWith('[')) {
                    break
                }
            }
        }
    }

    return $false
}

if ($Check) {
    $hasWorkaround = ($env:CARGO_PROFILE_DEV_DEBUG -eq '0') -or (Test-ProfileOverride)
    if ((Test-Windows10) -and -not $hasWorkaround) {
        Write-Output '[win10-msvc-workaround] Windows 10 detected without the Cargo dependency debug override. Run scripts\win10-msvc-workaround.ps1 test --locked or restore [profile.dev.package."*"] debug = 0 in Cargo.toml.'
    }
    exit 0
}

if (-not $CargoArgs -or $CargoArgs.Count -eq 0) {
    Write-Host 'Usage: .\scripts\win10-msvc-workaround.ps1 <cargo command and arguments>'
    Write-Host 'Example: .\scripts\win10-msvc-workaround.ps1 test --locked'
    exit 2
}

if (Test-Windows10) {
    $env:CARGO_PROFILE_DEV_DEBUG = '0'
    Write-Host '[win10-msvc-workaround] Windows 10 detected; CARGO_PROFILE_DEV_DEBUG=0 is set for this Cargo run.' -ForegroundColor Yellow
}

$exitCode = 0
Push-Location $workspace
try {
    & cargo @CargoArgs
    $exitCode = $LASTEXITCODE
}
finally {
    Pop-Location
}

exit $exitCode
