# Local Windows Installer Build & Verification Script for RustNotes (x86_64)
param(
    [switch]$SkipBuild,
    [switch]$Verify,
    [switch]$AllowExistingInstall,
    [string]$TargetDir = "target\release"
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

function Assert-PeX64 {
    param([string]$FilePath, [string]$Label)
    if (-not (Test-Path $FilePath)) {
        throw "$Label missing at '$FilePath'"
    }
    $bytes = [System.IO.File]::ReadAllBytes((Resolve-Path $FilePath))
    if ($bytes.Length -lt 0x40 -or $bytes[0] -ne 0x4D -or $bytes[1] -ne 0x5A) {
        throw "$Label at '$FilePath' is not a valid Windows PE binary"
    }
    $peOffset = [BitConverter]::ToInt32($bytes, 0x3C)
    $machine = [BitConverter]::ToUInt16($bytes, $peOffset + 4)
    if ($machine -ne 0x8664) {
        throw ("$Label architecture mismatch at '$FilePath': expected 0x8664 (x64), found 0x{0:X4}" -f $machine)
    }
}

function Find-InnoSetupCompiler {
    $cmd = Get-Command iscc -ErrorAction SilentlyContinue
    if ($cmd) {
        return $cmd.Source
    }
    $candidates = @(
        "C:\Program Files (x86)\Inno Setup 6\ISCC.exe",
        "C:\Program Files\Inno Setup 6\ISCC.exe",
        (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 6\ISCC.exe")
    )
    foreach ($candidate in $candidates) {
        if ($candidate -and (Test-Path $candidate)) {
            return $candidate
        }
    }
    throw "Inno Setup 6 (ISCC.exe) was not found. Install Inno Setup 6 or add ISCC.exe to PATH."
}

$RepoRoot = Split-Path $PSScriptRoot -Parent
Push-Location $RepoRoot
try {
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        $userCargo = Join-Path $env:USERPROFILE ".cargo\bin"
        if (Test-Path $userCargo) {
            $env:Path = "$userCargo;$env:Path"
        }
    }

    $cargoToml = Get-Content "Cargo.toml" -Raw
    if ($cargoToml -match '(?m)^version\s*=\s*"([^"]+)"') {
        $version = $Matches[1]
    } else {
        throw "Could not determine version from Cargo.toml"
    }

    if (-not $SkipBuild) {
        Write-Host "=== Building RustNotes v$version (Release x86_64) ===" -ForegroundColor Cyan
        cargo build --release
        if ($LASTEXITCODE -ne 0) {
            throw "cargo build --release failed with exit code $LASTEXITCODE"
        }
    }

    $absBuildDir = (Resolve-Path $TargetDir).Path
    $exePath = Join-Path $absBuildDir "rustnotes.exe"
    $dllPath = Join-Path $absBuildDir "pdfium.dll"
    if (-not (Test-Path $dllPath) -and (Test-Path "pdfium.dll")) {
        Copy-Item "pdfium.dll" -Destination $dllPath -Force
    }

    Assert-PeX64 -FilePath $exePath -Label "Release rustnotes.exe"
    Assert-PeX64 -FilePath $dllPath -Label "Release pdfium.dll"

    Write-Host "=== Verifying Runtime Before Packaging Installer ===" -ForegroundColor Cyan
    $stdoutLog = Join-Path $env:TEMP ("rustnotes-preinst-out-" + [Guid]::NewGuid().ToString("N").Substring(0, 8) + ".txt")
    $stderrLog = Join-Path $env:TEMP ("rustnotes-preinst-err-" + [Guid]::NewGuid().ToString("N").Substring(0, 8) + ".txt")
    try {
        $proc = Start-Process -FilePath $exePath `
            -ArgumentList "--verify-runtime" `
            -WorkingDirectory $absBuildDir `
            -Wait -PassThru -NoNewWindow `
            -RedirectStandardOutput $stdoutLog `
            -RedirectStandardError $stderrLog
        $outText = if (Test-Path $stdoutLog) { Get-Content $stdoutLog -Raw } else { "" }
        $errText = if (Test-Path $stderrLog) { Get-Content $stderrLog -Raw } else { "" }
        if (-not [string]::IsNullOrWhiteSpace($outText)) { Write-Host $outText.Trim() }
        if (-not [string]::IsNullOrWhiteSpace($errText)) { Write-Host $errText.Trim() -ForegroundColor Red }
        if ($proc.ExitCode -ne 0 -or $outText -notmatch "pdfium=initialized") {
            throw "Pre-installer --verify-runtime failed (exit=$($proc.ExitCode))"
        }
    }
    finally {
        Remove-Item -Force $stdoutLog, $stderrLog -ErrorAction SilentlyContinue
    }

    $iscc = Find-InnoSetupCompiler
    Write-Host "=== Compiling Windows Installer (v$version) with $iscc ===" -ForegroundColor Cyan
    & $iscc "/DMyAppVersion=$version" "/DBuildDir=$absBuildDir" "installer\rustnotes.iss"
    if ($LASTEXITCODE -ne 0) {
        throw "ISCC.exe failed with exit code $LASTEXITCODE"
    }

    $setupExe = "dist\RustNotes-Setup.exe"
    if (-not (Test-Path $setupExe)) {
        throw "Expected installer was not produced at '$setupExe'"
    }
    $setupSizeMb = (Get-Item $setupExe).Length / 1MB
    Write-Host ("Installer built: {0} ({1:N2} MB)" -f $setupExe, $setupSizeMb) -ForegroundColor Green

    if ($Verify) {
        $lifecycleDir = "dist\test-lifecycle"
        New-Item -ItemType Directory -Force -Path $lifecycleDir | Out-Null
        try {
            $baseNumeric = ($version -split '[-+]')[0]
            $parts = $baseNumeric.Split('.')
            $maj = [int]$parts[0]
            $min = if ($parts.Length -gt 1) { [int]$parts[1] } else { 0 }
            $pat = if ($parts.Length -gt 2) { [int]$parts[2] } else { 0 }

            if ($pat -gt 0) {
                $olderVer = "$maj.$min.$($pat - 1)"
            } elseif ($min -gt 0) {
                $olderVer = "$maj.$($min - 1).9"
            } elseif ($maj -gt 0) {
                $olderVer = "$($maj - 1).9.9"
            } else {
                $olderVer = "0.0.0-alpha"
            }
            $newerVer = "$maj.$min.$($pat + 1)"

            & $iscc "/DMyAppVersion=$olderVer" "/DBuildDir=$absBuildDir" "/O$lifecycleDir" "/FRustNotes-Setup-Older" "installer\rustnotes.iss"
            if ($LASTEXITCODE -ne 0) {
                throw "ISCC.exe failed building older lifecycle test installer (exit code $LASTEXITCODE)"
            }
            & $iscc "/DMyAppVersion=$newerVer" "/DBuildDir=$absBuildDir" "/O$lifecycleDir" "/FRustNotes-Setup-Newer" "installer\rustnotes.iss"
            if ($LASTEXITCODE -ne 0) {
                throw "ISCC.exe failed building newer lifecycle test installer (exit code $LASTEXITCODE)"
            }

            $verifyArgs = @{
                InstallerPath = $setupExe
                OlderInstallerPath = "$lifecycleDir\RustNotes-Setup-Older.exe"
                NewerInstallerPath = "$lifecycleDir\RustNotes-Setup-Newer.exe"
                ExpectedBaseVersion = $version
                ExpectedNewerVersion = $newerVer
            }
            if ($AllowExistingInstall) {
                $verifyArgs.AllowExistingInstall = $true
            }
            & ".\scripts\verify_installer.ps1" @verifyArgs
        }
        finally {
            Remove-Item -Recurse -Force $lifecycleDir -ErrorAction SilentlyContinue
        }
    }
}
finally {
    Pop-Location
}
