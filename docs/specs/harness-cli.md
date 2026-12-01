# harness CLI

`harness` applies packs from a harness checkout to a project. It reads
`harness.toml`, composes `AGENTS.md`, merges `mise.toml`, and copies pack
skills and configs. The CLI installs the harness without Node.

## Contents

- [Intent](#intent)
- [Scenarios](#scenarios)
- [Errors](#errors)
- [Contracts](#contracts)
- [Acceptance](#acceptance)

## Intent

A project adopts the harness by declaring packs and targets. The CLI turns
that declaration into rules, tool versions, tasks, and skills.

The install is idempotent: the same inputs produce the same files. Project
text outside managed markers stays untouched. A project can detect drift
without writing anything.

## Scenarios

1. **Initialize from a profile.** `harness init --project <dir> --repo
   <harness> --profile python-cli` writes `harness.toml` and syncs the
   project. Exit code is 0.
2. **Initialize with explicit packs.** `harness init --project <dir> --repo
   <harness> --pack spec-driven --target backend:backend:rust` writes a
   manifest with one pack and one target. `--no-sync` writes the manifest
   only.
3. **Refresh a project.** `harness sync --project <dir> --repo <harness>`
   applies the manifest. Managed files are updated; project text outside
   markers is preserved. Exit code is 0.
4. **Preview changes.** `harness sync --project <dir> --repo <harness>
   --check` lists created, updated, and unchanged files but writes nothing.
   It exits 1 when the project differs and 0 when it matches.
5. **Verify a project.** `harness check --project <dir> --repo <harness>` is
   the read-only form of the preview. It prints a drift or match message.
6. **Inspect composed rules.** `harness compose --project <dir> --repo
   <harness> --target backend` prints the composed `AGENTS.md` for the
   target. Without `--target` it prints the root file.
7. **Validate packs.** `harness doctor --repo <harness>` validates pack
   manifests, tasks, tools, and skill frontmatter. It prints the checked
   pack count.

## Errors

| Condition | Exit code |
| --- | --- |
| Success | 0 |
| Missing or invalid `harness.toml` | 1 |
| Sync conflict, duplicate skill, or missing check task | 1 |
| Project drift in check mode | 1 |
| Doctor problems | 1 |
| Unknown command | 2 |
| `init` without targets or with a malformed target | 2 |

Messages go to stderr with the `harness:` prefix. Warnings go to stderr with
the `warning:` prefix and do not fail the command.

A tool pinned by the project wins over the pack version, with a warning. A
task name that already exists in the project fails the sync.

## Contracts

**Command surface.**

| Command | Flags | Streams |
| --- | --- | --- |
| `init` | `--project`, `--profile`, `--pack`, `--target`, `--no-sync` | created files on stdout |
| `sync` | `--project`, `--check` | changes on stdout, warnings on stderr |
| `check` | `--project` | changes and result on stdout |
| `compose` | `--project`, `--target` | `AGENTS.md` on stdout |
| `doctor` | none | pack count on stdout, problems on stderr |

`--repo <dir>` is global and may appear anywhere. Without it the CLI reads
`HARNESS_REPO`, then searches the current directory, the executable
location, and their parents for `core/pack.toml`.

**Manifest.** `harness.toml` contains `packs`, an array of pack ids, and at
least one `[[targets]]` table. Each target has `dir`, `direction`, and
`language`. Directories are unique. v0 allows one target per language.

**Files.** `sync` owns the content between `<!-- harness:begin blocks -->`
and `<!-- harness:end blocks -->` in `AGENTS.md`. It owns the
`# harness:begin tools` and `# harness:begin tasks` regions in `mise.toml`.
Text outside these regions belongs to the project.

Skills are copied to `.agents/skills/<name>`. Pack `files/` trees are copied
to the project root and can overwrite same-named files.

## Acceptance

- `harness init --project <dir> --repo <harness> --profile python-cli`
  exits 0 and creates `harness.toml`, `AGENTS.md`, and `mise.toml`.
- `harness check --project <dir> --repo <harness>` exits 0 after a sync.
- A manual edit inside a managed block makes `harness check` exit 1 without
  rewriting the file.
- `harness compose --project <dir> --repo <harness>` prints the same content
  that `sync` writes to `AGENTS.md`.
- `harness doctor --repo <harness>` exits 0 on the harness repository.
- `harness nope` exits 2 with an unknown command message.
- `cargo test` and `mise run harness:check` pass in this repository.
