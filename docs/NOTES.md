# Notes

General observations, learnings, and design notes recorded during development.

## Toolchain & Environment
- Crate uses Rust Edition `2024` with MSRV `rust-version = "1.100.0"` in `Cargo.toml`.
- `rust-toolchain.toml` tracks `channel = "stable"` (`rustfmt`, `clippy`) so offline agent sandboxes can build without network access to `static.rust-lang.org`.

## Multi-Agent Setup
- **Canonical Rulebook:** `AGENTS.md` defines branch policy (`develop` integration, `main` downstream-only), commit attribution/trailers, and duties for `docusync`, `comlog`, and `build` agents; `CLAUDE.md` and `GEMINI.md` symlink to `AGENTS.md`.
- **Hook Enforcement:** `.githooks/pre-commit` checks `cargo fmt --all -- --check` on staged Rust/Cargo files and validates `v: 1` JSONL lines in `.ai/comlog.jsonl`; `.githooks/commit-msg` enforces `Actor-Kind` (`human`/`ai`/`hybrid`), `ai-<tool>` author matching, and `AI-Tool`/`AI-Model`/`AI-Harness` trailers (exempting trailing `chore(log):` commits).
- **Audit Log:** `.ai/comlog.jsonl` records structured `v: 1` commit batches and uses `.ai/comlog.jsonl merge=union` in `.gitattributes` to avoid append conflicts across branches.
- **Isolated Builds & Worktrees:** `.gitignore` ignores `.worktrees/` and `.build-target/` so `build` and parallel agents can check out detached worktrees and use isolated `CARGO_TARGET_DIR` paths without Cargo lock contention.
