---
name: grill-me
description: Challenge a Doom Resort design or plan through a sequence of decisions before implementation. Use for a request to question, stress-test, or refine a proposal.
---

# Resolve design choices

1. Read the [game description](../../../README.md), the relevant code, and the
   existing decisions. Verify each claim about current behavior. Use the available
   evidence to answer factual and routine technical questions yourself.
2. List the choices in order of dependency. Start with the choice that affects the
   player and is most difficult to reverse. Check the applicable consequences:

   - both game modes
   - controls and accessibility
   - pace
   - saved scores
   - audio
   - verification

3. Ask one question at a time. For each viable option, describe the result for the
   player. Recommend one option. Give a reason and a test. Wait for the answer
   before you ask about a dependent choice.

   For example, a higher downhill speed can decrease the time available to steer.
   Agree on the pace before you select speed values. Compare the options on the
   same part of the slope.

4. Record the answer. Remove the choices that it resolves. For a deferred choice,
   record its impact and the evidence that can open it again.
5. Summarize the decisions and the observable acceptance checks. If the user
   authorized edits, update the document that owns each decision. Do not implement
   the plan unless the user requested both.
