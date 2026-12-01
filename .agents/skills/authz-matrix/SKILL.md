---
name: authz-matrix
description: Design and test an authorization matrix with deny-by-default and object-level checks.
---

# Authorization matrix

1. List roles and actors.
2. List resources and actions.
3. Fill the matrix: allow or deny for each role and action.
4. Check object ownership, not only the action.
5. Return 401 without a session and 403 for a forbidden action.
6. Return the same 404 for a missing and a forbidden object when
   disclosure matters.
7. Write a test for every allowed and every denied cell.
8. Record the matrix in the spec or the threat model.
