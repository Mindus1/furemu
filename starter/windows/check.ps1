# 中文注入：中文 血 龍 火 山 水 金 木 土 屎
# Installs, starts and removes Hinagata: windows/check.ps1 <folder with the installer>
param([Parameter(Mandatory)][string]$Folder)
$ErrorActionPreference = 'Stop'

function Test-Window([string]$File) {
  $program = Start-Process $File -PassThru
  try {
    foreach ($i in 1..60) {
      Start-Sleep -Milliseconds 500
      $program.Refresh()
      if ($program.HasExited) { throw "Hinagata ended by itself with $($program.ExitCode)" }
      if ($program.MainWindowTitle -eq 'Hinagata') { "It has a window: $File"; return }
    }
    throw "There is no window: $File"
  } finally {
    if (-not $program.HasExited) { $program.Kill(); $program.WaitForExit() }
  }
}

function Invoke-Silently([string]$File) {
  (Start-Process $File '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART' -PassThru -Wait).ExitCode
}

$installed = "$env:LOCALAPPDATA\Programs\Hinagata"
$shortcut = "$([Environment]::GetFolderPath('Programs'))\Hinagata.lnk"
$entry = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\io.github.mindus1.hinagata_is1'
if ((Test-Path $installed) -or (Test-Path $entry)) { throw 'Hinagata is installed here already. This check would remove it.' }

$setup = (Get-Item "$Folder\*-setup.exe").FullName
# The second time is like installing a newer version over an older one.
foreach ($i in 1..2) {
  $code = Invoke-Silently $setup
  if ($code -ne 0) { throw "The installer ended with $code" }
}
if (-not (Test-Path $shortcut)) { throw 'There is no entry in the start menu' }
Test-Window "$installed\Hinagata.exe"

$program = Start-Process "$installed\Hinagata.exe" -PassThru
Start-Sleep 2
$code = Invoke-Silently "$installed\unins000.exe"
$program.Kill(); $program.WaitForExit()
if ($code -eq 0 -or -not (Test-Path "$installed\Hinagata.exe")) { throw 'It was removed while it was running' }

# What the user put there stays.
Set-Content "$installed\mine.txt" 'mine'
$code = Invoke-Silently "$installed\unins000.exe"
if ($code -ne 0) { throw "The uninstaller ended with $code" }
$left = @(Get-ChildItem $installed -Force).Name
if ("$left" -ne 'mine.txt') { throw "Left behind: $left" }
if ((Test-Path $shortcut) -or (Test-Path $entry)) { throw 'Windows still knows Hinagata' }
Remove-Item $installed -Recurse
'Installed, started and removed.'
