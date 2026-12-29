# Continue the Inkpipe migration with Claude Code

Open Claude Code at the Inkpipe repository root and paste the following prompt.

```text
Continue rebuilding Inkpipe in Blood. Start by reading AGENTS.md,
docs/blood-migration.md (current handoff, Wave 2 and Rust converter contract),
blood/README.md and blood/fixtures/legacy/compatibility.md. Inspect git status,
git worktree list and the history of blood/wave-2. Preserve uncommitted work.
C4 was approved at 67fd900d53 and merged at 1c562887dc. C5 is implemented on
blood/c5. Check the C5 row of the Wave 2 table for its review status before
doing anything else, and do not implement it again.

Use Sol at medium effort to implement and a fresh Astra at medium effort to
review the resulting commit. If those models are unavailable in Claude Code,
report the exact base and head and leave the review pending. Never mark your
own work approved. Keep Wave 3 blocked until the integrated C5 review passes.

While C5 is pending, review its diff, run the server as described in
blood/README.md and exercise /convert in a real browser, with and without the
htmx files. Reconnect during a conversion, run unzip -t on the download and
compare unzip -Z1 with blood/fixtures/legacy/kepub-entries.txt for the default
book. Fix what fails, record actual results in the migration plan, then merge
into blood/wave-2 and re-run every check there.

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
