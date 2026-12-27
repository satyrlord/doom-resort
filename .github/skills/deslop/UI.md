# Review game UI

Identify the next decision of the player on the affected screen. Compare the same
element in different states before you classify it as clutter. Check these questions:

- What does it tell the player?
- Which action does it signal?
- How does it support the 1980s resort setting?

| Candidate | Check before removal |
| --- | --- |
| Repeated heading or badge | Does it change with the game state or identify a separate group? |
| Accent bar, border, or glow | Does it show focus, selection, progress, or a time limit? |
| Nested panels or repeated backgrounds | Do they separate controls or keep text readable over snow? |
| Pulse or animation | Does it signal an event? Does it compete with a more urgent cue? |

For example, the [Pause menu](../../../src/ui/menu.rs) shows the switch and the volume of
each audio channel. A channel keeps its volume when it is off. Keep both values visible.
In the [heads-up display](../../../src/ui/hud.rs), the same badge can signal Ram or
Scoop-Drift. Examine both actions and the idle state.

Preserve the control hints and the visible focus. Make sure that players can identify a
status without color. For changes to words, use the [prose checks](PROSE.md).

Compare the same screen and state before and after the edit. Use
[isolated captures and play tests](../operate-app/SKILL.md). The preview shows only the
menu and the four zones. If a change affects Pause, the report, or focus, test it in play.

Report the inputs and the states that you verified. If you have only a screenshot, limit
the findings to its contents.
