---
name: operate-app
description: Launch Doom Resort in isolation for interactive play, screenshots, or a WAV preview. Use for a request to run the game, capture screenshots, or export audio.
---

# Operate the release build

1. From the repository root, build the current game with `cargo build --release`.
   If an active game locks the executable, do not stop that process. Report the lock.
2. Select one mode from the sections below. Before a visible or audible session, tell
   the user. The screenshot mode opens a window without music and sound.
3. For each play test, use `--silent`. For a test of music or sound, omit it.
4. Use a new working directory for each test session. The game keeps the scores and
   `assets/music/` there. Bevy loads the models and textures from the project through
   the child process variable `BEVY_ASSET_ROOT`.
5. Check the output of the selected mode. Keep the requested evidence. Close only the
   sessions that you started for the test.
6. Report the mode, the exit code, the output paths, and each action that you did not
   test.

## Launch from PowerShell 7.4 or later

Run this setup from the project root. If Cargo uses a different target directory,
change the release path.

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

### Export offline audio

Run this command. Check the exit code. Then open `preview.wav` in the session
directory.

```powershell
$game = Start-Process @launch -WindowStyle Hidden -ArgumentList '--export-audio-preview','preview.wav' -Wait
$game.ExitCode
```

### Capture screenshots

Run this command. Check the exit code. Then examine all five PNG files in the
`previews` directory of the session. Compare the menu and the four zones with the
[capture stages](../../../src/preview.rs). Look for missing assets, even if all files
exist. The asset load has a timeout.

```powershell
$game = Start-Process @launch -ArgumentList '--capture-preview','previews' -Wait
$game.ExitCode
```

### Start an interactive session

1. For a custom playlist test, put authorized test files in the `assets/music/`
   directory of the session.
2. For a play test, run `$game = Start-Process @launch -ArgumentList '--silent'`.
   This option disables playback for the entire session.
   For a live audio test only, run `$game = Start-Process @launch`.
3. Make sure that the game window has focus. Use the
   [controls](../../../README.md) and look at each transition.
4. If window access is unavailable, report the actions that you did not test.
5. Close the game. Then check `$game.HasExited`.
