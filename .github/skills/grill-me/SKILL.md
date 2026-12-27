---
name: grill-me
description: Challenge a Doom Resort design or plan through a sequence of decisions before implementation.
---

# Resolve design choices

1. Read the [game description](../../../README.md), relevant code, and
   existing decisions. Verify claims about current behavior. Resolve factual
   and routine technical questions from available evidence.
2. List choices in dependency order. Start with the hardest decision to
   reverse that affects the player. Check consequences for both modes,
   controls, accessibility, pacing, persistence, audio, and verification
   where relevant.
3. Ask one question at a time. Explain what the player would experience
   with each viable option. Recommend one option and give a reason and a
   test. Wait for the answer before proceeding to dependent choices.

   For example, a proposal to increase downhill speed can affect the time
   available to steer. Establish the intended pace before choosing speed
   values. Compare approach times and control on the same stretch of terrain.

4. Record the answer and remove branches it resolves. Identify any deferred
   choice, its impact, and the evidence needed to revisit it.
5. Summarize decisions and observable acceptance checks. If edits are
   authorized, update the document that owns each decision. Keep discussion
   separate from implementation unless the user requests both.
