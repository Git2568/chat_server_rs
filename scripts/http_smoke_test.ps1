# Simple HTTP smoke test for the chat server API.
# Usage: powershell -ExecutionPolicy Bypass -File scripts\http_smoke_test.ps1

$base = "http://localhost:3000"

function Show-Result($label, $result) {
    Write-Host "== $label =="
    $result | ConvertTo-Json -Depth 5
    Write-Host ""
}

try {
    $health = Invoke-RestMethod "$base/healthz"
    Show-Result "healthz" $health

    $loginBody = @{ username = "alice"; password = "pw" } | ConvertTo-Json
    $login = Invoke-RestMethod -Method Post -Uri "$base/api/login" -Body $loginBody -ContentType "application/json"
    Show-Result "login" $login

    $guilds = Invoke-RestMethod "$base/api/guilds"
    Show-Result "guilds" $guilds

    $messages = Invoke-RestMethod "$base/api/channels/1/messages"
    Show-Result "messages" $messages

    Write-Host "HTTP smoke test completed."
    exit 0
}
catch {
    Write-Host "HTTP smoke test failed:"
    Write-Host $_
    exit 1
}
