# qarn

A Rust CLI that applies [qarness](https://github.com/AlexFives/qarness)
packs to a project. It initializes `AGENTS.md`, `mise.toml`, and
`.agents/skills` from a `harness.toml` configuration and keeps managed
blocks in sync.

Behavior is specified in [docs/specs/qarness-cli.md](docs/specs/qarness-cli.md).

## Requirements

- Rust 1.100 or newer to build.
- A qarness checkout with `core/`, `languages/`, `directions/`, `practices/`,
  and `profiles/`. The CLI reads packs from that checkout.

## Build

```sh
cargo build --release
cargo install --path .
```

## Usage

```sh
qarn init --project <dir> --profile rust-ts-fullstack
qarn init --project <dir> --pack spec-driven --target backend:backend:rust
qarn sync --project <dir>
qarn check --project <dir>
qarn compose --project <dir> --target backend
qarn doctor
```

Point the CLI at a qarness checkout with `--repo <dir>` or `HARNESS_REPO`.
Without either, it searches the current directory, the executable location,
and their parents for `core/pack.toml`.

- `init` writes `harness.toml` from a profile or explicit packs and targets,
  then runs `sync` unless `--no-sync` is passed.
- `sync` writes managed blocks and copies skills and pack files.
- `check` is `sync --check`: it reports differences without writing and
  exits 1 when the project differs.
- `compose` prints one composed `AGENTS.md` without writing anything.
- `doctor` validates pack manifests, tasks, tools, and skill frontmatter.

Exit codes: `0` for success, `1` for an expected error, and `2` for a usage
error.

## Parity

The composition logic mirrors `scripts/sync.ts` in the qarness repository.
On a sample full-stack project with two targets and eight packs the CLI
produced byte-identical files and console output.

## Development

```sh
mise run check
```

The test suite composes real packs from a qarness checkout. It looks for a
sibling `../qarness` directory; set `HARNESS_TEST_REPO` to point elsewhere.
