# Run on a clean Windows runner. Do not replace an existing installation.
param([string]$Directory = 'target/installer')

$ErrorActionPreference = 'Stop'
$shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'Doom Resort.lnk'
$registration = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\satyrlord.doom-resort_is1'
if ((Test-Path $registration) -or (Test-Path $shortcut)) {
    throw 'Doom Resort is already installed.'
}

function Invoke-SetupProgram($Program, $Options) {
    $process = Start-Process -FilePath $Program -WindowStyle Hidden -Wait -PassThru `
        -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART $Options"
    if ($process.ExitCode -ne 0) { throw "$Program failed with code $($process.ExitCode)." }
}

$setup = @(Get-ChildItem -LiteralPath $Directory -Filter 'Doom-Resort-*-windows-x64-setup.exe')
if ($setup.Count -ne 1) { throw 'Expected one Windows installer.' }
$app = Join-Path $setup[0].DirectoryName "Doom Resort $([guid]::NewGuid())"
Invoke-SetupProgram $setup[0].FullName "/DIR=`"$app`""
try {
    $version = (Get-ItemProperty $registration).DisplayVersion
    if ($setup[0].Name -ne "Doom-Resort-v$version-windows-x64-setup.exe") {
        throw 'The installed version differs from the installer name.'
    }
    if ((Get-FileHash 'target/release/doom-resort.exe').Hash -ne (Get-FileHash "$app\doom-resort.exe").Hash) {
        throw 'The installed executable differs from the release build.'
    }
    $link = (New-Object -ComObject WScript.Shell).CreateShortcut($shortcut)
    if ($link.TargetPath -ne "$app\doom-resort.exe" -or $link.WorkingDirectory -ne $app) {
        throw 'The Start menu shortcut has an incorrect target or folder.'
    }
    $files = git ls-files -- assets licenses CREDITS.md LICENSE.md
    if ($LASTEXITCODE -ne 0) { throw 'Cannot list the game files.' }
    foreach ($file in $files) {
        if ((Get-FileHash $file).Hash -ne (Get-FileHash "$app\$file").Hash) {
            throw "The installed copy of $file differs from the original."
        }
    }
    $personal = 'doom_resort_scores.json', 'doom_resort_options.json', 'assets\music\test.mp3'
    foreach ($file in $personal) {
        if (Test-Path "$app\$file") { throw "The installer included $file." }
        Set-Content -LiteralPath "$app\$file" -Value 'test'
    }
} finally {
    Invoke-SetupProgram "$app\unins000.exe"
}
if ((Test-Path "$app\doom-resort.exe") -or (Test-Path $shortcut) -or (Test-Path $registration)) {
    throw 'Windows did not remove the game.'
}
foreach ($file in $personal) {
    if ((Get-Content -LiteralPath "$app\$file") -ne 'test') { throw "Uninstall changed $file." }
    Remove-Item -LiteralPath "$app\$file"
}
[IO.Directory]::Delete("$app\assets\music")
[IO.Directory]::Delete("$app\assets")
[IO.Directory]::Delete($app)
