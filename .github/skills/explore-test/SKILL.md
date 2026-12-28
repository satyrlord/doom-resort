---
name: explore-test
description: Play-test a feature in the native game and report reproducible bugs and usability issues. Use for a request to try a feature, reproduce a bug in play, or test controls and menus.
---

# Explore a feature

1. Define one player goal and an observable result. Compare the
   [controls](../../../README.md), the implementation, and the relevant tests.
   List the actions, input methods, states, and limits in scope.
2. Start an [isolated interactive session](../operate-app/SKILL.md). Record the
   build, the mode, the input device, the window size, and the initial state.
   The terrain is fixed per map. Nearby trees, visitors and parked cars can vary.
3. Do the normal path first. Then check each relevant edge in the same build.

   - For motion, try a short press, a hold, a release, and a direction change.
     Test the first hop and the mid-air slam separately.
   - For menus, check focus, back, pause, resume, and repeated confirmation.
     Look for one press that affects two screens.
   - For run transitions, check a town hall hit and a miss. Check the report,
     restart and **Next Map**.
   - For saved scores, close the game. Then open it again in the same isolated
     session directory.
   - For controllers, check input events and physical rumble separately.
     A keyboard result does not verify a gamepad.

4. Record each action and its result immediately. For each issue, record these
   items:

   - the expected result and the observed result
   - the reproduction steps
   - the frequency
   - the evidence

   Try the steps again from a known state. Find out whether the failure depends on
   the location or on the input.
5. Close the test instance. Keep the evidence that the report needs.
6. If the user requested repairs, correct each confirmed cause. Then repeat its
   reproduction steps. If not, do not change the code.
7. Report the confirmed defects in order of impact. Then report the usability
   concerns, the verified actions, and the gaps. If you cannot interact with the
   window, report that limit. Preview frames alone do not verify a play session.
