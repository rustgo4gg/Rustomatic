# Rustomatic Agent & Contribution Rules

This file is the canonical rulebook for all human contributors and AI tools (`claude`, `codex`, `gemini`, `deepseek`, etc.) working on this repository.

## 1. Branch & Worktree Policy

- **`develop`** is the active integration branch. All feature work, documentation updates, and agent outputs land on `develop`.
- **`main`** is strictly downstream of `develop` (updated only via `develop -> main` merges/PRs). Never commit directly to `main`.
- **Isolated worktrees:** Agents working on separate tasks or branches should use temporary `git worktree`s under `.worktrees/` on short-lived branches off `develop`, verify their changes, and signal readiness to integrate onto `develop`.

## 2. Commit Attribution & Trailers

Every commit (except trailing `chore(log): ...` commits) must attribute its origin clearly so human and AI contributions can be audited side by side.

### Git Author
- **Human:** `Gaurav Gupta <rustgo4gg@tauapps.dev>`
- **AI / Hybrid:** `ai-<tool> <ai-<tool>@rustomatic.local>`
  - Canonical tool names: `ai-claude`, `ai-codex`, `ai-gemini`, `ai-deepseek`
- Leave `GIT_COMMITTER_NAME` / `GIT_COMMITTER_EMAIL` as the repository maintainer.

### Required Commit Trailers
- **Human commits:**
  ```text
  Actor-Kind: human
  ```
- **AI or Hybrid commits:**
  ```text
  Actor-Kind: ai          # or: hybrid
  AI-Tool: <tool>         # e.g. gemini, claude, codex, deepseek
  AI-Model: <model>       # exact model identifier
  AI-Harness: <harness>   # e.g. agy, claude-code, codex-cli
  ```

## 3. Agent Duties

### `docusync`
Updates project documentation and commits/signals onto `develop` (never directly onto `main`). Split into two scoped modes:
- **`Docusync notes | todo | roadmap`** (`notesync`):
  - Owns `docs/NOTES.md`, `docs/TODO.md`, and `docs/ROADMAP.md`.
  - Reads current `develop` state and session observations. Markdown-only; no Cargo build required.
- **`Docusync arch | design | rs`** (`archsync`):
  - Owns architecture/design docs under `docs/architecture/` (HLD, LLD, Architecture) and `///`/`//!` `rustdoc` comments in `*.rs` files.
  - Inspects source code (`src/**/*.rs`, `Cargo.toml`) and compares against `main` via read-only `git diff main...develop` or a read-only worktree when needed.
  - Must pass `cargo doc --no-deps --locked` and `cargo test --doc --locked` before signaling ready.

### `comlog`
Plans atomic, forward-buildable commits, enforces verification gates, and maintains the `.ai/comlog.jsonl` audit trail:
1. Group pending changes into minimal, logical commits (`C1..Cn`).
2. Before each commit, verify:
   - `cargo fmt --all -- --check`
   - `cargo clippy --all-targets --all-features -- -D warnings`
   - `cargo test --locked --all-targets --all-features`
3. Commit `C1..Cn` with the required Author and Trailers.
4. Once `C1..Cn` exist and their exact SHAs are known, append one `v: 1` JSONL record to `.ai/comlog.jsonl` and create a final `chore(log): record <actor> actions` commit (which is itself not re-logged).

#### `.ai/comlog.jsonl` Schema (`v: 1`)
Each line is a single JSON object:
```json
{
  "v": 1,
  "id": "20261128T152900Z-01",
  "ts": "2026-11-28T15:29:00Z",
  "actor": {
    "kind": "ai",
    "name": "gemini",
    "harness": "agy",
    "model": "gemini-2.5-pro",
    "reviewed_by": "gaurav"
  },
  "git": {
    "branch": "develop",
    "base_sha": "<parent-sha-before-batch>",
    "commits": ["<sha1>", "<sha2>"],
    "author": "ai-gemini <ai-gemini@rustomatic.local>"
  },
  "action": {
    "type": "feat",
    "agent_role": "comlog",
    "summary": "Short summary of batch",
    "files": ["file1", "file2"]
  },
  "checks": {
    "fmt": "pass",
    "clippy": "pass",
    "test": "pass"
  },
  "review": {
    "tags": [],
    "reverted_by": null
  }
}
```

### `build`
Generates `dev`, `release`, or branch-specific builds without disturbing the active working tree:
- Always checks out the target ref into a temporary `git worktree` (detached `HEAD` under `.worktrees/`).
- Always sets an isolated `CARGO_TARGET_DIR` (under `.build-target/`) to avoid Cargo `target/` lock contention.
- Uses `--locked` (`cargo build --locked` or `cargo build --release --locked`).
- Never modifies tracked source files; cleans up temporary worktrees after reporting artifact paths and build status.

### `prgen`
Generates platform-agnostic Pull/Merge Request payloads (`title`, `base`, `head`, `labels`, CommonMark `body`, and structured JSON) suitable for GitHub, GitLab, Bitbucket, Gitea/Forgejo, Azure DevOps, or CLI automation:
- **Triggers:** `PRGEN` (defaults to `develop...HEAD` on topic branches, or `main...develop` when on `develop`) or explicit `PRGEN <base> [<head>]`.
- **Read-only inspection:** Reads `git status` (warns if dirty or unpushed), `git log` + trailers, `git diff --stat` / targeted diffs, `.ai/comlog.jsonl` entries in `<base>..<head>`, and `docs/TODO.md` context. Never modifies tracked files, never creates commits, and never logs to `.ai/comlog.jsonl`.
- **Universal Markdown body sections:** `## Summary`, `## Changes`, `## Verification`, `## Attribution` (human & `ai-<tool>` / model / harness breakdown across commits), and `## Notes / Follow-ups`.
- **Output:** Presents copy-pasteable `Title`, `Body`, and structured JSON (`v: 1`), and optionally writes gitignored local drafts to `.ai/pr-drafts/<head>.md` and `.ai/pr-drafts/<head>.json`.

## 4. Local Hook Activation

Enable the versioned Git hooks once per clone:
```bash
git config core.hooksPath .githooks
```
