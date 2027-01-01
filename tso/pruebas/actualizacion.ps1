# Instala una versión publicada en un Windows limpio y comprueba si se actualiza sola. La usa asistencia-probar.yml.
param([string]$Programa, [string]$Anterior, [string]$Esperada, [string]$Casilla, [int]$Segundos = 110)
$ErrorActionPreference = 'Stop'
$app = $Programa -replace '-Instalable$', ''
$url = "https://tuserveronline.com/descargas/actualizacion/$Programa-$Anterior.exe"
$bajado = "$env:RUNNER_TEMP\$Programa.exe"; Invoke-WebRequest $url -OutFile $bajado
"Firma: $((Get-AuthenticodeSignature $bajado).Status)"
# Sin -Wait: esperaría también a los procesos que deja abiertos, y se actualiza en medio minuto.
Start-Process $bajado '--silent-install'
$exe = "$env:ProgramFiles\$app\$app.exe"; $clave = "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\$app"
function Estado {
  $s = Get-Service $app -ErrorAction SilentlyContinue
  [pscustomobject]@{ Archivo = (Get-Item $exe -ErrorAction SilentlyContinue).VersionInfo.FileVersion
    Registro = (Get-ItemProperty $clave -ErrorAction SilentlyContinue).DisplayVersion; Servicio = "$($s.Status)"
    Procesos = (Get-CimInstance Win32_Process -Filter "Name='$app.exe'" | ForEach-Object { ($_.CommandLine -replace '.*exe"?\s*', '').Trim() + "@$($_.SessionId)" }) -join ' ' }
}
foreach ($i in 1..60) { $e = Estado; if ($e.Servicio -eq 'Running') { break }; Start-Sleep 1 }
"Instalado: $e"
if ($e.Archivo -ne $Anterior) { throw "no se ha instalado la $Anterior" }
if ($Casilla) { Start-Process $exe "--option allow-auto-update $Casilla"; Start-Sleep 3; "Casilla: $Casilla" }
Start-Process $exe
$t = Get-Date; $antes = ''
while (((Get-Date) - $t).TotalSeconds -lt $Segundos) {
  $e = "$(Estado)"; if ($e -ne $antes) { "{0,4:n0} s  {1}" -f ((Get-Date) - $t).TotalSeconds, $e; $antes = $e }
  if (((Get-Date) - $t).TotalSeconds -gt 12 -and -not $leido) { $leido = 1; "--- Pantalla"; & "$PSScriptRoot\leer-pantalla.ps1" $app; "---" }
  Start-Sleep 2
}
$fin = Estado; "Final: $fin"; "--- Pantalla"; & "$PSScriptRoot\leer-pantalla.ps1" $app
"--- Registro"
Get-ChildItem "$env:APPDATA\$app\log", "$env:SystemRoot\ServiceProfiles\LocalService\AppData\Roaming\$app\log" -Recurse -Filter *.log -ErrorAction SilentlyContinue |
  Select-String 'updat|actualiz|versi|hwcodec' | ForEach-Object { "$($_.Filename): $($_.Line)".Substring(0, [Math]::Min(260, "$($_.Filename): $($_.Line)".Length)) } | Select-Object -Last 30
if ($fin.Archivo -ne $Esperada -or $fin.Registro -ne $Esperada -or $fin.Servicio -ne 'Running') { throw "se esperaba la $Esperada con el servicio en marcha" }
"CORRECTO: $Esperada"
