Stop-Process -Name front-desk -ErrorAction SilentlyContinue
Start-Process powershell -WorkingDirectory $PWD -ArgumentList '-NoExit','-Command','.\serve.ps1'
Write-Host "Starting the server..."
foreach ($i in 1..60) {
    Start-Sleep -Seconds 2
    if ((curl.exe -s http://127.0.0.1:8080/hello) -like "Hello*") { Write-Host "Ready"; return }
}
Write-Host "Not ready. Check the server window for an error."
