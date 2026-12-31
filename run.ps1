# Stops the old server, then starts the newest version in this window.
Set-Location $PSScriptRoot
Get-Process front-desk -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep 1
cargo run
