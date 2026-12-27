$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    $metadata = cargo metadata --format-version 1 --no-deps --locked | ConvertFrom-Json
    if ($LASTEXITCODE) { throw 'Cargo metadata failed' }
    $version = $metadata.packages[0].version
    cargo build --release --locked
    if ($LASTEXITCODE) { throw 'Build failed' }
    $exe = Join-Path $metadata.target_directory 'release/CursorFluxRust.exe'
    $folder = Join-Path $metadata.target_directory 'package'
    New-Item -ItemType Directory -Force -Path $folder | Out-Null
    $name = "CursorFlux-$version-rust-win-x64.zip"
    $archive = Join-Path $folder $name
    Compress-Archive -LiteralPath $exe, "$PSScriptRoot/CursorFlux.ico" -DestinationPath $archive -Force
    $sum = (Get-FileHash $archive -Algorithm SHA256).Hash.ToLowerInvariant()
    Set-Content -LiteralPath "$archive.sha256" -Encoding ascii -Value "$sum  $name"
    Write-Output $archive
} finally {
    Pop-Location
}
