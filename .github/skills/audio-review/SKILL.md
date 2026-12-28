---
name: audio-review
description: Listen to Doom Resort music and sound effects to assess balance, timing, and audible defects. Use for a request about how the game sounds, a custom playlist, or a WAV preview.
---

# Review game audio

1. Identify the requested source. Use one of these sources:

   - the supplied file
   - a new [offline export](../operate-app/SKILL.md)
   - a capture of live play

   For a live defect, record the game state, the device path, and the action.
2. Listen to the complete recording before you interpret measurements.
   If direct audio input is available, use it. For a long file, listen to
   consecutive clips in order. Record your first impressions with timestamps.
3. Compare each cue with the music and the snow roll sound. Listen for clicks,
   masked cues, stereo imbalance, and distortion.

   - For the 12-second export, compare the impacts and the fanfare with the event
     times in [render_preview](../../../src/audio/mod.rs).
   - Only the synthesized band responds to combos. The export crossfades from Congress
     Square to the town theme at four seconds. To test combo changes, play in an isolated
     copy with all five soundtrack files absent.

4. Measure the relevant properties separately. The export is stereo 16-bit PCM
   at 44,100 Hz.

   - Check the duration, the channel activity, and the peaks.
   - If a cue is suspect, trace it through the synth or foley mixer to its caller.

5. For a playlist, pause, or device defect, check live playback.

   - Test an empty `assets/music/` folder and the return to the resort soundtrack.
   - Make sure that you still hear the sound effects.

6. If the user requested a repair, correct the cause. Then repeat the same
   listening test.
7. Report what you heard, what you measured, and what you inferred as separate
   items. Identify each missing time range and unavailable audio input.
   Limit each conclusion to the source that you checked.

The offline export does not use the audio device or live events. A clean file
does not prove output latency, controller response, or playlist behavior.
