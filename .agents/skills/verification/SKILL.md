---
name: verification
description: Back a change with command output by running a targeted check first, then the project-wide check, with an explicit report.
---

# Verifying a change

1. List the checks that cover the changed behavior.
2. Run the narrowest check. If it fails, fix the cause and rerun.
3. Run the project-wide check: `mise run harness:check` or the task the
   project defines.
4. Attach the commands and results to the report. Do not call work done
   without passing output.
5. If a check is unavailable, state the reason and the risk that remains.
