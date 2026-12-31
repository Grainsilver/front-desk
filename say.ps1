param([string]$message)
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
@{ message = $message } | ConvertTo-Json | Set-Content chat.json -Encoding ascii
curl.exe -sS -H "Content-Type: application/json" -d "@chat.json" http://127.0.0.1:8080/chat
Write-Host ""
