---
name: coverage-gate
description: Raise branch coverage to 90% with meaningful tests instead of checks added for the counter.
---

# Coverage

1. Run the coverage task and open the report with uncovered lines.
2. For each line identify the behavior it implements.
3. Add a test for the behavior, not for the line.
4. Check the exceptions: generated code, migrations, `TYPE_CHECKING`,
   `Protocol`, `@overload`.
5. Do not add `# pragma: no cover` for the threshold. An exception needs a
   justification.
6. Rerun the report and make sure the new tests fail when behavior breaks.
