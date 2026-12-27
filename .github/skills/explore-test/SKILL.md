---
name: explore-test
description: Play-test a feature in the native game and report reproducible bugs and usability issues.
---

# Explore a feature

1. Define one player goal and an observable outcome. Compare the
   [controls](../../../README.md), implementation, and relevant tests.
   List the actions, input methods, states, and limits in scope.
2. Start an [isolated interactive session](../operate-app/SKILL.md). Record
   the build, mode, input device, window size, and starting state. Record
   the seed if available. A new run can generate a different slope.
3. Exercise the normal path first. Check each relevant edge in the same build.

   - For motion, try a short press, a hold, a release, and a direction change.
     Distinguish the first hop from a mid-air slam.
   - For menus, check focus, cancel, pause, resume, and repeated confirmation.
     Watch for one press that affects two screens.
   - For run transitions, check the finale or next lap, report, and restart.
     Check score persistence by reopening the same isolated session directory.
   - For controllers, distinguish input events from physical rumble.
     A keyboard result cannot verify a gamepad.

4. Record actions and results as they occur. For each issue, capture the
   expected result, observed result, reproduction steps, frequency, and evidence.
   Retry from a known state. Distinguish location-dependent failures from
   repeatable input errors.
5. Close the test instance. Keep the evidence needed for the report. List
   confirmed defects by impact, then usability concerns, verified actions,
   and gaps. If you cannot interact with the window, report that limit.
   Preview frames alone do not verify a play session.
6. Only if the request includes repairs, fix confirmed causes and repeat
   their reproduction steps.
