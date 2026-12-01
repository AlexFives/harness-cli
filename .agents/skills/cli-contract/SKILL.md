---
name: cli-contract
description: Describe a CLI command as a contract — arguments, streams, exit codes, configuration, and idempotency.
---

# CLI command contract

1. Name the command with a verb and describe one task.
2. List arguments, flags, and defaults.
3. Set the configuration priority: flags, environment, file, defaults.
4. Describe `stdout` for data and `stderr` for diagnostics.
5. Pin the exit codes: `0`, `1`, `2`, and `130`.
6. Check idempotency and behavior on rerun.
7. Cover the exit code, streams, and final files with tests.
