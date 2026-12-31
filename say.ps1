param([string]$message, [switch]$new)
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$file = "conversation.txt"
if ($new -and (Test-Path $file)) { Remove-Item $file }
$body = @{ message = $message }
if (Test-Path $file) { $body.conversation_id = (Get-Content $file).Trim() }
$body | ConvertTo-Json | Set-Content chat.json -Encoding ascii
$raw = curl.exe -sS -H "Content-Type: application/json" -d "@chat.json" http://127.0.0.1:8080/chat
if (-not $raw) { return }
$answer = $raw | ConvertFrom-Json
if ($answer.conversation_id) { $answer.conversation_id | Set-Content $file -Encoding ascii }
if ($answer.reply) { $answer.reply } else { $raw }
