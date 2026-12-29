# Continue the Inkpipe migration with Claude Code

Open Claude Code at the Inkpipe repository root and paste the following prompt.

```text
Continue rebuilding Inkpipe in Blood. Start by reading AGENTS.md,
docs/blood-migration.md (current handoff, Wave 2 and Rust converter contract),
blood/README.md and blood/fixtures/legacy/compatibility.md. Inspect git status,
git worktree list and the history of blood/wave-2. Preserve uncommitted work.
Check for an existing blood/c5 branch before creating a worktree. C4 was
approved at 67fd900d53 and merged at 1c562887dc. Use the latest integrated
state as your base. Implement the next unfinished part of C5.

Use Sol at medium effort to implement and a fresh Astra at medium effort to
review the resulting commit. If those models are unavailable in Claude Code,
prepare the implementation and tests on a separate branch, report the exact
base and head for Astra, and leave the review pending. Never mark your own
work approved. Keep Wave 3 blocked until the integrated C5 review passes.

The native server currently renders the browser shell and persists settings.
/convert only checks small uploads. Make the first real book work end to end
with blood/fixtures/legacy/synthetic.cbz and no provider credentials.

1. Under blood/, inspect app/server, web/shell, features/settings,
   platform/http and platform/kcc. The native reactor buffers 64 KiB. Stream the
   multipart file to a private per-job directory with bounded memory. Keep
   the existing limits for settings. Accept a CBZ file and optional JSON
   options at POST /api/convert/start. Return a UUID. Reject other extensions,
   unsafe filenames and unsupported profiles. Preserve settings across jobs.
2. Share the existing bounded Rust KCC queue. Use an operator-controlled
   executable path. Imported settings and requests can never select a binary.
   Serve GET /api/convert/progress?id= as SSE with replay on reconnect and
   exactly one terminal event per stream. Report real queue, start and result
   events. Send a keepalive every five seconds while running. Captured KCC
   stderr can be silent. Never invent page counts or percentages. Document
   any remaining gap.
3. Stream the reported output once at GET /api/convert/download?id= with
   the correct filename and MIME type for KEPUB, EPUB or CBZ. Test missing,
   running, failed, duplicate and expired IDs. Clean up after cancellation,
   failure, download, shutdown and ten-minute expiry. Verify another queued
   job still succeeds. Keep the server responsive during uploads and SSE.
4. Wire the /convert page to the real workflow, including visible errors,
   retry and unsupported settings. Exercise a real browser, reconnect during
   conversion, run unzip -t on the download and compare unzip -Z1 with
   blood/fixtures/legacy/kepub-entries.txt for the default book. Record actual
   results, outstanding limitations and the next step in the migration plan.
   See blood/web/host/README.md for the browser bindings already tested.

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
