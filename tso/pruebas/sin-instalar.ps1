# Abre en un Windows limpio el programa sin instalar y comprueba si se actualiza solo y queda listo. La usa asistencia-probar.yml.
# -Ocupar: segundos que otro proceso retiene el canal interno, como hace un antivirus que abre antes su propia copia.
param([string]$Anterior, [string]$Esperada, [int]$Ocupar = 0, [int]$Segundos = 90)
$ErrorActionPreference = 'Stop'
$app = 'TuServerOnline-Asistencia'
$d = New-Item -ItemType Directory "$env:RUNNER_TEMP\sin-instalar"; $exe = "$d\$app.exe"
Invoke-WebRequest "https://tuserveronline.com/descargas/actualizacion/$app-$Anterior.exe" -OutFile $exe
"Firma: $((Get-AuthenticodeSignature $exe).Status)"
if ($Ocupar) {
  $canal = New-Object IO.Pipes.NamedPipeServerStream("$app\query", 'InOut', 1)
  "Canal ocupado durante $Ocupar s"
}
Start-Process $exe
$t = Get-Date; $antes = ''
while (((Get-Date) - $t).TotalSeconds -lt $Segundos) {
  $s = ((Get-Date) - $t).TotalSeconds
  if ($canal -and $s -ge $Ocupar) { "{0,4:n0} s  --- Pantalla con el canal ocupado" -f $s; & "$PSScriptRoot\leer-pantalla.ps1" $app; $canal.Dispose(); $canal = $null; "--- Canal libre" }
  $p = @(Get-CimInstance Win32_Process -Filter "Name like '$app%'")
  $e = "v$((Get-Item $exe -ErrorAction SilentlyContinue).VersionInfo.FileVersion) procesos=$($p.Count) archivos=$((Get-ChildItem $d).Name -join ',')"
  if ($e -ne $antes) { "{0,4:n0} s  {1}" -f $s, $e; $antes = $e }
  Start-Sleep -Milliseconds 700
}
"--- Pantalla"; $pantalla = & "$PSScriptRoot\leer-pantalla.ps1" $app | Out-String; $pantalla
"--- Registro"
Get-ChildItem "$env:APPDATA\$app\log" -Recurse -Filter *.log -ErrorAction SilentlyContinue | Select-String 'updat|actualiz|hwcodec|ipc server' |
  ForEach-Object { $l = "$($_.Filename): $($_.Line)"; $l.Substring(0, [Math]::Min(260, $l.Length)) } | Select-Object -Last 40
$v = (Get-Item $exe).VersionInfo.FileVersion
if ($v -ne $Esperada) { throw "se esperaba la $Esperada y está la $v" }
if ($pantalla -match 'Generando|Generating|No está listo|Not ready' -or $pantalla -notmatch '(?m)\| (Listo|Ready)\s*$') { throw 'no ha quedado listo para recibir la conexión' }
if (Select-String 'Check hwcodec config' "$env:APPDATA\$app\log\*CURRENT.log") { throw 'la versión nueva ha comprobado la tarjeta gráfica' }
if (Get-ChildItem $d -Filter *.anterior*) { throw 'no se ha borrado la copia anterior' }
"CORRECTO: $Esperada"
