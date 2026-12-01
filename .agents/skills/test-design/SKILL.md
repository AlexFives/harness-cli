---
name: test-design
description: Choose a test tier and describe observable behavior without tying the test to implementation details.
---

# Test design

1. Choose the tier: unit for invariants and scenarios, integration for
   adapters, e2e for the user path.
2. State one observable behavior and one failure reason.
3. Describe the test case with six fields: a short description, `Entity`,
   `Given`, `Input`, `Then`, `Side effects`; mark missing effects as `none`.
4. Prepare data with a factory, perform the action, check the result.
5. Cover the boundaries: empty value, limit, error, repeated call.
6. Use parametrization for a table of similar cases.
7. Make sure the test fails before the implementation and fails for the
   expected reason.

Do not check private methods and internal calls when behavior can be checked
through the public interface.
