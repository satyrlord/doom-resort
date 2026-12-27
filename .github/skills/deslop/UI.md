# Review game UI

Identify the player's next decision on the affected screen. Compare the same
element across states before you classify it as clutter. Check what it tells
the player, which action it signals, or how it supports the 1980s resort setting.

| Candidate | Check before removal |
| --- | --- |
| Repeated heading, badge, or status dot | Does it change with the game state or identify a separate group? |
| Accent bar, border, or glow | Does it mark focus, selection, progress, or a time limit? |
| Nested panels or repeated backgrounds | Do they separate controls or keep text readable over snow? |
| Pulse or animation | Does it signal an event? Does it compete with a more urgent cue? |

For example, the [Pause menu](../../../src/ui/menu.rs) shows both the audio
switch and the volume. A muted channel retains its level. Keep both values
visible. In the [heads-up display](../../../src/ui/hud.rs), the same badge
can signal Ram or Scoop-Drift. Inspect both actions and the idle state.

If a static dot beside the volume suggests a live status, remove the dot.
Preserve control hints and visible focus. Check that players can identify
status without relying on color alone. For wording changes, use the
[prose checks](PROSE.md).

Compare the same screen and state before and after the edit. Use
[isolated captures and play tests](../operate-app/SKILL.md). The preview
covers the menu and four zones. Test Pause, the report, and changes of focus
in play when affected. Report which inputs and states you verified. If you
only have a screenshot, limit findings to what it shows.
