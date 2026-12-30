# Continue the Inkpipe migration with Claude Code

Open Claude Code at the Inkpipe repository root and paste the following prompt.

```text
Continue rebuilding Inkpipe in Blood. Start by reading AGENTS.md,
docs/blood-migration.md (current handoff, Wave 2 and Rust converter contract),
blood/README.md and blood/fixtures/legacy/compatibility.md. Inspect git status,
git worktree list and the history of blood/wave-2. Preserve uncommitted work.
C5, D1, D2 and the Koguchi redesign are approved and merged, and Wave 3 is open.
D3 and D4 are built but not merged: read docs/agents/handoff-wave-3.md for
what is left, and docs/agents/blood-rules.md. New pages follow docs/design/README.md and
blood/web/shell/README.md. Check for existing blood/d* branches before
creating a worktree, and use the latest integrated state as your base.

Implement the next unfinished Wave 3 row. D1-D4 depend only on C5 and can run
in parallel, each in its own worktree on blood/<id>. Read the row's deliverable
and acceptance test, and start from a failing acceptance case. Changes to root
manifests, routing, process composition, shared contracts and CI go through one
integrator, so never let two branches rewrite a shared file at once.

Read blood/features/convert/README.md first. It documents the connection model:
a bounded handler pool, a closed connection after every response and a lock
around ordinary routes. D1's /api/jobs/ws and any other long-lived or streaming
route need their own limit there. Pipeline jobs must share the existing KCC
queue instead of opening a second one.

Use Sol at medium effort to implement and a fresh Astra at medium effort to
review the resulting commit. If those models are unavailable in Claude Code,
ask the user which models to use. The owner accepted a Sonnet implementer and
an Opus reviewer for C5. Never mark your own work approved. Fix what the review
finds, have the new head rechecked, record actual results in the migration
plan, then merge into blood/wave-2 and re-run every check there.

All new app code and tests use Blood 0.0.25. No handwritten JavaScript or
TypeScript. Preserve the active Bun app, repos/ and the pinned Rust snapshot
from ../kcc. Never run Docker, standalone rar or unrar, or bypass macOS
protections. Use synthetic data only. Never open the user's live database.
Set a disposable absolute path for each run with these two commands.

scratch=$(cd "$(mktemp -d)" && pwd -P)
export INKPIPE_DATA_DIR="$scratch/data"

Disk space is limited. Reuse the main checkout's blood/dist/bin/kcc-rust
by absolute path in linked worktrees. If a build is necessary, run
make -C blood kcc then make -C blood clean-build. Preserve the installed
binary, ../kcc/target, shared caches and other people's worktrees.

Follow blood/README.md for the frozen check, child build, uncached Blood
tests with INKPIPE_KCC_TEST_BINARY, lint, native and Wasm builds. Finish
with bun run test and bun run typecheck from the repository root. Report
test totals, review status, changed paths and any remaining blockers.
Keep commits local. Do not push, deploy or retire the legacy app.
```
