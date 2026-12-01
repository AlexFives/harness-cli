---
name: spec-change
description: Drive a change through the spec by updating docs/specs and describing scenarios, errors, contracts, and acceptance before implementation.
---

# Change through the spec

Use this skill when behavior changes or a new capability appears.

1. Find the existing spec in `docs/specs/`. If there is none, create a file
   from the `spec-driven` practice template.
2. Describe the intent in the intro paragraph, then add `## Contents` with
   links to sections.
3. List scenarios, edge cases, and errors.
4. In `## Contracts`, state guarantees and interface declarations. For
   generated interfaces, link the source contract.
5. In `## Acceptance`, put verifiable criteria: a command, expected result,
   or observable behavior.
6. Only then move to the contract and the test.

Check links and structure with the project command, usually
`mise run docs:check`.
