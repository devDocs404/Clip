#Requires -Version 5.1
[CmdletBinding()]
param(
    [string]$Directory = ''
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$repo = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
if (-not $Directory) {
    $Directory = Join-Path $repo 'dist'
}

$uninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\devDocs404.Clip_is1'
$appPathsKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\App Paths\clip.exe'
$startMenuShortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'Clip.lnk'

if (Test-Path -LiteralPath $uninstallKey) {
    throw 'Run this test on a machine without a registered Clip setup installation.'
}
if (Test-Path -LiteralPath $startMenuShortcut) {
    throw "Start Menu shortcut already exists at $startMenuShortcut; refusing to interfere."
}

$setups = @(Get-ChildItem -LiteralPath $Directory -File -Filter 'Clip-v*-windows-x86_64-setup.exe')
if ($setups.Count -ne 1) {
    throw "Expected exactly one setup package in $Directory, found $($setups.Count)."
}
$setup = $setups[0].FullName
if ($setups[0].Name -cnotmatch '^Clip-v([0-9]+\.[0-9]+\.[0-9]+)-windows-x86_64-setup\.exe$') {
    throw "Unexpected setup filename: $($setups[0].Name)"
}
$version = $Matches[1]

$portable = Join-Path $Directory 'Clip-windows-x86_64.exe'
if (-not (Test-Path -LiteralPath $portable -PathType Leaf)) {
    throw "Portable binary not found at $portable."
}

$root = Join-Path ([IO.Path]::GetTempPath()) ('clip-setup-test-' + [guid]::NewGuid().ToString('N'))
$install = Join-Path $root 'Clip App'
$target = Join-Path $install 'clip.exe'

$configFile = Join-Path ([Environment]::GetFolderPath('ApplicationData')) 'Clip\config.toml'
$configBefore = if (Test-Path -LiteralPath $configFile -PathType Leaf) {
    (Get-FileHash -LiteralPath $configFile -Algorithm SHA256).Hash
} else {
    ''
}

function Run-Process([string]$Executable, [string[]]$Options) {
    $process = Start-Process -FilePath $Executable -ArgumentList $Options -WindowStyle Hidden -PassThru -Wait
    if ($process.ExitCode -ne 0) {
        throw "$Executable exited with code $($process.ExitCode)."
    }
}

function Assert-Condition([bool]$Condition, [string]$Message) {
    if (-not $Condition) {
        throw "FAIL: $Message"
    }
    Write-Host "PASS: $Message"
}

$flags = @(
    '/VERYSILENT',
    '/SUPPRESSMSGBOXES',
    '/NORESTART',
    '/SP-',
    ("/DIR=`"$install`""),
    '/TASKS=""'
)

New-Item -ItemType Directory -Path $root -Force | Out-Null
try {
    $logPath = Join-Path $root 'setup.log'
    Run-Process $setup ($flags + ("/LOG=`"$logPath`""))

    Assert-Condition (Test-Path -LiteralPath $uninstallKey) 'Uninstall registry key was created'
    $registered = Get-ItemProperty -LiteralPath $uninstallKey
    Assert-Condition ($registered.DisplayName -ceq 'Clip') 'DisplayName is registered as Clip'
    Assert-Condition ($registered.DisplayVersion -ceq $version) "DisplayVersion matches $version"
    Assert-Condition ($registered.InstallLocation.TrimEnd('\') -ieq $install) 'InstallLocation matches target directory'
    Assert-Condition ($registered.DisplayIcon -ieq $target) 'DisplayIcon points to installed clip.exe'

    Assert-Condition (Test-Path -LiteralPath $appPathsKey) 'App Paths registry key was created for clip.exe'
    $appPathValue = (Get-ItemProperty -LiteralPath $appPathsKey).'(default)'
    Assert-Condition ($appPathValue -ieq $target) 'App Paths default value points to installed clip.exe'

    Assert-Condition (Test-Path -LiteralPath $startMenuShortcut -PathType Leaf) 'Start Menu shortcut Clip.lnk was created'
    $shell = New-Object -ComObject WScript.Shell
    $shortcutObj = $shell.CreateShortcut($startMenuShortcut)
    Assert-Condition ($shortcutObj.TargetPath -ieq $target) 'Start Menu shortcut targets installed clip.exe'

    Assert-Condition ((Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash -ceq (Get-FileHash -LiteralPath $portable -Algorithm SHA256).Hash) 'Installed binary matches release payload'
    Assert-Condition ((Get-Item -LiteralPath $target).VersionInfo.ProductVersion -ceq $version) "Installed binary ProductVersion matches $version"

    $uninstaller = $registered.UninstallString.Trim('"')
    Run-Process $uninstaller @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART')

    Assert-Condition (-not (Test-Path -LiteralPath $target)) 'Uninstall removes installed clip.exe'
    Assert-Condition (-not (Test-Path -LiteralPath $startMenuShortcut)) 'Uninstall removes Start Menu shortcut'
    Assert-Condition (-not (Test-Path -LiteralPath $uninstallKey)) 'Uninstall removes Uninstall registry entry'
    Assert-Condition (-not (Test-Path -LiteralPath $appPathsKey)) 'Uninstall removes App Paths registry entry'

    $configAfter = if (Test-Path -LiteralPath $configFile -PathType Leaf) {
        (Get-FileHash -LiteralPath $configFile -Algorithm SHA256).Hash
    } else {
        ''
    }
    Assert-Condition ($configBefore -ceq $configAfter) 'Install and uninstall preserve user Clip config'
} catch {
    $logPath = Join-Path $root 'setup.log'
    if (Test-Path -LiteralPath $logPath -PathType Leaf) {
        Get-Content -LiteralPath $logPath -Tail 45 | Write-Host
    }
    throw
} finally {
    if (Test-Path -LiteralPath $uninstallKey) {
        $registered = Get-ItemProperty -LiteralPath $uninstallKey
        if ($registered.InstallLocation.TrimEnd('\') -ieq $install) {
            $uninstaller = $registered.UninstallString.Trim('"')
            if (Test-Path -LiteralPath $uninstaller -PathType Leaf) {
                $p = Start-Process -FilePath $uninstaller -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART') -WindowStyle Hidden -PassThru -Wait
                $null = $p
            }
        }
    }
    $resolved = (Resolve-Path -LiteralPath $root).ProviderPath
    $temp = [IO.Path]::GetFullPath([IO.Path]::GetTempPath()).TrimEnd('\') + '\'
    if ($resolved.StartsWith($temp, [StringComparison]::OrdinalIgnoreCase) -and [IO.Path]::GetFileName($resolved).StartsWith('clip-setup-test-')) {
        Remove-Item -LiteralPath $resolved -Recurse -Force
    }
}
