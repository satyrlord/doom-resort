---
name: operate-app
description: Launch Doom Resort in isolation for interactive play, screenshots, or a WAV preview.
---

# Operate the release build

1. Build the current game with `cargo build --release` from the repository root.
   If a running game locks the executable, preserve that process.
2. Select one mode below. Tell the user before a visible or audible session.
   Screenshot capture opens a window with music and sound off.
   Use `--silent` for all play tests except tests of music or sound.
3. Use a new working directory for each test session.
   Scores and `assets/music/` use this directory.
   Bevy loads models and textures from the project through
   the child process variable `BEVY_ASSET_ROOT`.
4. Check the output for the selected mode. Keep requested evidence.
   Close only sessions you started for the test.

## Launch from PowerShell 7.4 or later

Run this setup from the project root. Use the actual release path if Cargo
uses a different target directory.

```powershell
$root = (Get-Location).Path
$exe = (Get-Item -LiteralPath .\target\release\doom-resort.exe -ErrorAction Stop).FullName
$session = New-Item -ItemType Directory -Path (Join-Path $env:TEMP "doom-resort-$([guid]::NewGuid())") -ErrorAction Stop
$launch = @{
    FilePath = $exe
    WorkingDirectory = $session.FullName
    Environment = @{ BEVY_ASSET_ROOT = $root }
    PassThru = $true
    ErrorAction = 'Stop'
}
```

For offline audio, run the following command. Check the exit code and open
`preview.wav` in the session directory.

```powershell
$game = Start-Process @launch -WindowStyle Hidden -ArgumentList '--export-audio-preview','preview.wav' -Wait
$game.ExitCode
```

For screenshots, run the following command. Check the exit code and inspect
all five PNGs in the session's `previews` directory. Compare the menu and
four zones with [the capture stages](../../../src/preview.rs). The load wait
has a timeout. Check for missing assets even if all files exist.

```powershell
$game = Start-Process @launch -ArgumentList '--capture-preview','previews' -Wait
$game.ExitCode
```

For interactive tests, run `$game = Start-Process @launch -ArgumentList '--silent'`.
This option disables playback for the entire session.
Only for a live audio test, run `$game = Start-Process @launch`.
For a custom playlist test, first put authorized test files in the session's `assets/music/`.
Use the [controls](../../../README.md) in the game window. Verify focus before
input and observe each transition. If window access is unavailable, state
which actions remain untested. Check `$game.HasExited` after you close it.
