param(
    [ValidateSet("x86_64", "arm64")]
    [string]$Arch = "x86_64",
    [string]$BinaryPath = ""
)

$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$version = (Select-String '^version = "([^"]+)"' "$root/Cargo.toml").Matches[0].Groups[1].Value
$out = New-Item -ItemType Directory -Force -Path "$root/dist/windows"

if ([string]::IsNullOrWhiteSpace($BinaryPath)) {
    $BinaryPath = Join-Path $root "target/release/Spotirs.exe"
}
if (-not (Test-Path $BinaryPath)) {
    throw "Missing Windows binary: $BinaryPath"
}

$portable = Join-Path $out "Spotirs-$version-windows-$Arch.exe"
$setup = Join-Path $out "Spotirs-$version-windows-$Arch-Setup.exe"

Copy-Item $BinaryPath $portable -Force
Copy-Item $portable $setup -Force
# Setup removes this trailer when it installs the portable payload.
[IO.File]::AppendAllText($setup, "Spotirs.Setup.v1", [Text.Encoding]::ASCII)

$sumsPath = Join-Path $out "SHA256SUMS-windows-$Arch.txt"
$lines = @()
foreach ($file in @($portable, $setup)) {
    $hash = (Get-FileHash -Path $file -Algorithm SHA256).Hash.ToLowerInvariant()
    $name = Split-Path $file -Leaf
    $lines += "$hash  $name"
}
[IO.File]::WriteAllText($sumsPath, ($lines -join "`n") + "`n", [Text.UTF8Encoding]::new($false))

# Self-verify generated SHA-256 hashes
foreach ($line in Get-Content $sumsPath) {
    if ($line -match '^([0-9a-f]{64})  (.+)$') {
        $expected = $Matches[1]
        $targetFile = Join-Path $out $Matches[2]
        $actual = (Get-FileHash -Path $targetFile -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($actual -ne $expected) {
            throw "SHA-256 verification failed for $($Matches[2]): expected $expected, got $actual"
        }
    }
}

Write-Host "SHA-256 verified ($Arch):"
Get-Content $sumsPath
Get-Item $portable, $setup, $sumsPath
