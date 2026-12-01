---
name: secret-hygiene
description: Find secrets in code, configs, and logs, move them to a store, and lock the fix with tests.
---

# Secret hygiene

1. Run `security:secrets` and review every finding.
2. Move a real secret to the environment or a secret store.
3. Remove it from code, fixtures, images, and CI logs.
4. Rotate the exposed secret and check its scope.
5. Mask the field in the logger and cover masking with a test.
6. Confirm the scan is clean and the value is gone from the diff.
