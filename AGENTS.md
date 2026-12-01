# Project rules

<!-- harness:begin blocks -->

<!-- pack: core -->
## Change order

1. **Spec.** For new behavior, add or update the spec in `docs/specs/` first.
   Describe scenarios, errors, and acceptance criteria in the `## Acceptance`
   section.
2. **Contract.** If the project uses an external HTTP contract, update
   TypeSpec and regenerate artifacts first. Check client compatibility
   against the generated OpenAPI. Implement the server and client against
   the contract.
3. **Test.** Declare signatures and types. Write a test for observable
   behavior, confirm it fails for the expected reason, then implement the
   behavior and rerun the test.
4. **Verification.** Run `mise run harness:check`. When the build or startup
   changes, exercise the matching scenario from the README.

## Boundaries and contracts

- The spec, contract, implementation, tests, and dependency lockfiles must
  agree with each other.
- In the spec's `## Contracts` section, list the guarantees of the scenario
  and link the affected interface declarations. For generated interfaces,
  name the source contract.
- Describe a protocol shared by several capabilities in `docs/protocols/` and
  reference it from specs. Record messages, interaction order, state
  transitions, and errors.
- Do not edit generated files by hand: change the source and regenerate.

## Documentation

- Write project files in the language the user chooses. If no language is
  chosen, use English.
- Reply to the user in the language of their request.
- Headings and links must be exact. Internal links are checked together
  with anchors.
- Align terms with the project style; put disputed forms in a glossary.

## Before handoff

- Checks are green and command output is attached to the report.
- The change stays within the agreed scope.
- No temporary files, debug output, or commented-out code remain.

## Documentation style

- Keep one sentence under 30 words. Split a long sentence.
- The intro paragraph explains the purpose of the document, then
  `## Contents` follows.
- Headings describe the section content, without generic words.
- Links point to existing files and anchors.
- Code in examples must run or be explicitly marked as a fragment.

## Git

- One commit, one logical change.
- Write the message in the imperative, in English: `Add project access API`.
- Do not commit secrets, local paths, or build artifacts.
- Check `git status` and `git diff` before committing.
- Commit generated contract artifacts together with the TypeSpec source.

## Temporary scripts

- Write one-off and helper commands as POSIX sh scripts with the
  `#!/usr/bin/env sh` header and `set -eu`.
- Do not use bash, fish, or zsh syntax: only POSIX sh features.
- Move complex logic into a program in the project language: Node/TypeScript
  or Rust. Keep the script as the entry point.
- Keep permanent checks and builds in `mise` tasks; use scripts for temporary
  and helper commands.

## Verification

A readiness claim is backed by command output. Run the targeted check for the
changed area first, then the project-wide check. If a check is unavailable,
name the reason and the remaining risk.

- Reproduce a failing test first, then fix the cause.
- Do not replace a check with code reading when the command is available.
- After a failure, run the narrowest relevant check, not the entire suite.
<!-- /pack: core -->

<!-- pack: spec-driven -->
## Specs

A spec lives in `docs/specs/<capability>.md` and describes behavior before
implementation.

- After the intro paragraph add `## Contents` with links to sections.
- Describe scenarios, edge cases, and errors.
- In `## Contracts` list the scenario guarantees and interface declarations.
- In `## Acceptance` put verifiable criteria.
- When behavior changes, update the spec together with code and tests.

rumdl checks the heading structure with rule `MD043`, and vale checks style.
The template for a new document lives in the `spec-driven` practice.
<!-- /pack: spec-driven -->

<!-- pack: docs-quality -->
## Documentation checks

`mise run docs:check` checks Markdown structure, style, and local links.
`mise run docs:links` checks external links.

- Add new documents to `docs/` and link them from README or AGENTS.
- Headings must match link anchors.
- Do not leave links to removed sections.
<!-- /pack: docs-quality -->

<!-- pack: testing -->
## Testing

A test describes observable behavior, not implementation details. One test
checks one failure reason.

- Unit tests do not touch the network, write to disk, or depend on wall-clock
  time.
- External dependencies are replaced by fakes; real services are checked only
  in the integration tier.
- A bug is reproduced by a failing test first, then fixed.
- A flaky test is a defect: fix or delete it; do not rerun it.
- Test data is built by factories; shared mutable fixtures are not used.

### Test case format

Every test case is documented next to the test: a short description of the
checked behavior and five mandatory fields.

- `Entity:` — the tested entity: a function, method, or scenario.
- `Given:` — preparation data and state before the call.
- `Input:` — input data of the call.
- `Then:` — expected result.
- `Side effects:` — observable side effects; `none` if there are none.

```python
def test_expired_token_is_rejected() -> None:
    """Reject an expired token.

    Entity: TokenValidator.validate
    Given: token expired one minute ago
    Input: token = expired_token
    Then: TokenExpired error
    Side effects: none
    """
```

Fields are mandatory, follow the given order, and cannot be empty. The
language pack checks the format with its own task, for example
`python:check:tests`.

### Coverage

- Project branch coverage is at least 90%.
- Generated code, migrations, `if TYPE_CHECKING`, `Protocol` bodies, and
  `@overload` are excluded.
- `# pragma: no cover` is allowed for unreachable or platform branches and
  requires a justification in review.
- Coverage does not replace behavior checks: a test without an assertion does
  not count.

### Mutations

- Mutation score is at least 80% on changed modules.
- A surviving mutation needs a new test or a documented equivalence proof.
- The mutation run is a separate language task, not part of the fast
  `harness:check`.

### Properties

Use property-based tests for invariants and input parsing when they give more
than examples. The generator must be reproducible by seed.
<!-- /pack: testing -->

<!-- pack: ci -->
## CI

CI runs the same mise tasks as the local checkout. A workflow installs
tools, calls tasks, and caches results. It contains no build logic of its
own.

### Workflows

- Pin every third-party action to a commit SHA, not to a tag.
- Set `permissions: contents: read` unless the job needs more.
- Set `concurrency` with `cancel-in-progress: true` for branch builds.
- Cache the mise tool directory and the language caches: cargo, pnpm, uv.
- Install project dependencies in a step before the checks.
- Keep one job per repository until a matrix earns its cost.
- Do not add CI-only scripts. Add a mise task and call it from the
  workflow.

### Checks

- `ci:github` runs `actionlint` and `zizmor` over `.github/workflows`.
- `ci:gitlab:yaml` runs `yamllint`; `ci:gitlab:lint` runs `glab ci lint`.
  `ci:gitlab` combines both.
- `ci:shell` runs `shellcheck` in POSIX sh mode over `scripts/*.sh`.
- Mutation runs, dependency audits, and container scans belong to
  scheduled jobs, not to every pull request.
- Run a dependency audit in a separate workflow with a weekly cron and
  `mise run audit`.

### Templates

Workflow templates live in the pack and are copied by hand. The project
owns its workflow files and can adapt triggers and branches.
<!-- /pack: ci -->

<!-- pack: security -->
## Security

Security rules apply to every layer. The threat model decides which controls
are required; the default answer is deny.

### Threat model

- Keep a short model in `docs/security/threat-model.md` for each external
  capability: assets, actors, trust boundaries, and data classes.
- Update the model when an interface, a data flow, or an actor changes.
- Use the `threat-model` skill and the pack template to draft it.

### Boundaries and input

- Validate input at the boundary: type, length, range, and format.
- Prefer allowlists. Reject unknown fields and unknown states.
- Limit request size, file size, time, and concurrency.
- Resolve paths against a fixed root and reject traversal.
- Do not fetch user-supplied URLs without an egress allowlist.

### Authentication and authorization

- Authenticate in the inbound adapter; authorize in the scenario.
- Deny by default. Every action checks the actor, the resource, and the
  operation.
- Check object ownership, not only the route. A missing and a forbidden
  object return the same error.
- Use short-lived tokens and hash passwords with Argon2id.
- Use CSRF tokens for cookie sessions and a CORS allowlist for browsers.

### Secrets

- Read secrets from the environment or a secret store, never from code.
- A secret has no default value.
- Secrets never reach logs, traces, error responses, or client bundles.
- Mask secret fields in the logger and cover masking with a test.
- Rotate secrets and keep the smallest scope.
- Run `security:secrets` and enable platform secret scanning.

### Data

- Classify data as public, internal, personal, or secret.
- Collect the minimum, keep it for a defined period, and delete on request.
- Encrypt in transit and at rest.
- Personal data never reaches logs, metrics labels, or traces.

### Errors and responses

- Return a stable error code and a generic message; keep details in logs.
- Do not expose stack traces, SQL, file paths, or upstream responses.
- Rate-limit authentication, password reset, and expensive operations.
- Fail closed when a check cannot run.

### Cryptography

- Use standard libraries; do not invent schemes.
- Use a CSPRNG for tokens, salts, and nonces.
- Store keys in a KMS or secret store, not in the image.
- Set password hashing parameters explicitly and record the chosen values.

### Web and API

- Send security headers: CSP, HSTS, X-Content-Type-Options, frame-ancestors.
- Set cookies HttpOnly, Secure, and SameSite.
- Encode output for its context; do not build HTML by concatenation.
- Verify webhook signatures and reject replayed requests.
- Return generic authentication errors.

### Tests

- Cover the authorization matrix: role, resource, and action.
- Test denial paths: 401, 403, and 404 semantics.
- Test that secrets and personal data do not appear in responses and logs.
- Add a regression test for every fixed security defect.
<!-- /pack: security -->

<!-- pack: cli -->
## CLI

A utility is a set of commands with predictable behavior. The main scenario
must work non-interactively.

### Streams

- Result data goes to `stdout`.
- Diagnostics and progress go to `stderr`.
- Exit code `0` means success, `1` an expected error, `2` a usage error.
- `Ok` from `Result` yields `0`; `Err` yields `1` and a message on `stderr`.

### Commands

- A command is named with a verb: `build`, `sync`, `check`.
- Every command has `--help` and `--version`.
- Flags are validated before side effects.
- Rerunning an idempotent command does not change the result.

### Configuration

Priority: flags → environment variables → config file → defaults. State the
source of each value in `--help` or the docs.

### Interactivity

- By default a command asks no questions.
- A destructive action requires `--yes` or explicit confirmation.
- `Ctrl+C` exits with code `130` without leaving temporary files.

### Tests

Check the exit code, `stdout`, and `stderr` as a contract. For commands that
touch files, use a temporary directory and check the final state.
<!-- /pack: cli -->

<!-- pack: rust -->
## Rust

The code is built as a Cargo workspace. `mise.toml` sets the Rust version,
and `Cargo.lock` resolves dependencies.

### Commands

- `mise run rust:fmt` — formatting.
- `mise run rust:check` — formatting, Clippy, `cargo-machete`, tests.
- `mise run rust:test` — workspace tests.
- `mise run rust:deny` — dependency policy: advisories, licenses, bans, and
  sources.
- `mise exec -- cargo …` — a one-off command with the pinned toolchain.

### Errors

- The domain and application layer return their own error types.
- `anyhow` is allowed at the binary boundary and in adapters, but does not
  leak into ports and the domain.
- Do not use `unwrap` and `expect` in library code; Clippy forbids them.
- Return errors with context: what was done, which input, what was expected.

### Async

- Do not block the executor: move CPU work and blocking I/O to
  `spawn_blocking`.
- Keep locks and transactions in the smallest scope.
- Document public async functions: cancellation, timeouts, operation order.

### Modules and documentation

- Name a module by purpose, not by file type.
- Document the public API in rustdoc: input limits, errors, guarantees.
- Widen visibility as needed; do not add `pub` without a reason.
- Do not edit generated crates: change the contract or the postprocessing.

### Dependencies

- `cargo-deny` reads `deny.toml` from the repository root.
- Run `rust:deny` on a schedule and before releases, not in the fast check.
- A new license or source needs a deliberate `deny.toml` change.
- Fix an advisory by upgrading; ignore only with a reason and an expiry.

### Tests

- Unit tests live next to the code, integration tests in `tests/`.
- Mark tests with external services with `#[ignore]` and run them as a
  separate task.
- New behavior starts with a failing test of the observable result.
<!-- /pack: rust -->

<!-- harness:end blocks -->
