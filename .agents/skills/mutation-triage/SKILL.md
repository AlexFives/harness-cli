---
name: mutation-triage
description: Analyze surviving mutations, tell a missing test from an equivalent mutation, and keep the score at 80% or higher.
---

# Mutation triage

1. Run the language mutation task and collect surviving mutants.
2. For each mutant read the change and decide whether it changes observable
   behavior.
3. If behavior changes, add a test that fails on the mutant.
4. If the mutation is equivalent, record the proof in the report and do not
   add a pointless test.
5. Rerun. A score below 80% on changed modules blocks handoff.

Do not tune tests to a specific mutation: check the behavior contract.
