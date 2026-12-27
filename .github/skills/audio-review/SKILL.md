---
name: audio-review
description: Listen to Doom Resort music and sound effects to assess balance, timing, and audible defects.
---

# Review game audio

1. Identify the requested source. Use the supplied file, a fresh
   [offline export](../operate-app/SKILL.md), or a capture of actual gameplay.
   For a live issue, record the game state, device path, and action.
2. Listen to the complete recording before you interpret measurements.
   Use audio input directly when available. For long files, use consecutive
   clips in order. Record first impressions with timestamps.
3. Check how well each cue survives the music and rolling sound. For the
   12-second export, compare the rising intensity and individual impacts with
   the event times in [export_audio_preview](../../../src/audio/mod.rs).
   Check for clicks, masking, stereo imbalance, and distortion.
4. Measure relevant properties separately. The current export uses stereo
   16-bit PCM at 44,100 Hz. Check duration, channel activity, and peaks.
   Trace a suspect cue through the synth or foley mixer and its caller.
5. For playlist, pause, or device issues, check live playback. Test the
   empty playlist and the return to built-in music when relevant. Verify that
   sound effects remain audible.
6. Report what you heard, what you measured, and what you inferred. Identify
   missing time ranges or unavailable audio input. Limit conclusions to the
   source you checked. For requested fixes, repeat the same listening test.

The offline export bypasses the device and live event delivery. A clean file
cannot establish output latency, controller response, or playlist behavior.
