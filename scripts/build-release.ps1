$ErrorActionPreference = "Stop"
$version = (Get-Content package.json -Raw | ConvertFrom-Json).version
$outDir = "dist-release"

Write-Host "==> 1/4 Stopping running AI Pulse..." -ForegroundColor Cyan
Get-Process -Name "ai-pulse" -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 400

Write-Host "==> 2/4 Building frontend & native hook binary (ai-pulse-hook.exe)..." -ForegroundColor Cyan
npm run build; if ($LASTEXITCODE -ne 0) { throw "npm run build failed" }
cargo build --release --manifest-path src-tauri/Cargo.toml --bin ai-pulse-hook; if ($LASTEXITCODE -ne 0) { throw "cargo build ai-pulse-hook failed" }
New-Item -ItemType Directory -Force -Path "src-tauri/resources" | Out-Null
Copy-Item "src-tauri/target/release/ai-pulse-hook.exe" "src-tauri/resources/ai-pulse-hook.exe" -Force
$hookLen = (Get-Item "src-tauri/resources/ai-pulse-hook.exe").Length
if ($hookLen -lt 1024) {
  throw "ai-pulse-hook.exe is invalid ($hookLen bytes); aborting release build."
}

Write-Host "==> 3/4 Building Tauri NSIS Installer..." -ForegroundColor Cyan
npx tauri build; if ($LASTEXITCODE -ne 0) { throw "npx tauri build failed" }

Write-Host "==> 4/4 Packaging Portable ZIP & SHA256SUMS.txt..." -ForegroundColor Cyan
if (Test-Path $outDir) { Remove-Item $outDir -Recurse -Force }
New-Item -ItemType Directory -Force -Path "$outDir/portable" | Out-Null

Copy-Item "src-tauri/target/release/ai-pulse.exe" "$outDir/portable/"
Copy-Item "src-tauri/target/release/ai-pulse-hook.exe" "$outDir/portable/"
Compress-Archive -Path "$outDir/portable/*" -DestinationPath "$outDir/AI-Pulse-v$version-windows-x64-portable.zip" -Force
Remove-Item "$outDir/portable" -Recurse -Force

Get-ChildItem "src-tauri/target/release/bundle/nsis/*.exe" -ErrorAction SilentlyContinue | ForEach-Object {
  Copy-Item $_.FullName "$outDir/AI-Pulse-v$version-windows-x64-setup.exe"
}

Get-ChildItem $outDir -File | ForEach-Object {
  $h = (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower()
  "$h  $($_.Name)"
} | Set-Content "$outDir/SHA256SUMS.txt" -Encoding utf8

Write-Host "==> Release artifacts ready in $outDir/:" -ForegroundColor Green
Get-ChildItem $outDir | Format-Table Name, @{N="SizeMB";E={[Math]::Round($_.Length/1MB,2)}}
