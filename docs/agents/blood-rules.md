# Rules for Blood implementers and reviewers

Read first: docs/blood-status.md, AGENTS.md, CONTEXT.md, docs/blood-migration.md, blood/README.md,
blood/features/convert/README.md, blood/web/shell/README.md, blood/app/server/README.md,
blood/platform/http/README.md, blood/fixtures/legacy/README.md and compatibility.md. The legacy
TypeScript under packages/ is the behaviour reference, including its tests.

Toolchain: export PATH="$HOME/.blood/bin:$PATH" and export BLOOD_TOOLCHAIN=0.0.28 (the
default may differ, and not every launcher follows the pin in `blood/workspace.blood`). `blood guide TOPIC` teaches the
language, `blood show SYMBOL` inspects code. Read-only upstream source at the pinned commit,
with pkg/http and tests: /private/tmp/inkpipe-blood-v0.0.28 (temporary, may be gone, and the full
gates need it or `BLOOD_SOURCE`). Converter binary, by absolute path:
/Users/thomasdeconinck/Projects/perso/inkpipe/blood/dist/bin/kcc-rust. Never compile KCC.

Boundaries

- Work in the checkout and branch your task names. Do not create a worktree or branch the owner has not
  agreed to. Leave another agent's worktree read-only.
- All new app code and tests are Blood. No handwritten JavaScript or TypeScript, not even in strings.
  Unmodified htmx releases with the checksums in blood/web/host/README.md are allowed as operator
  assets, and the release ships them from blood/release/assets. Every page must still work without them.
- No changes under packages/, repos/, blood/vendor/kcc or ../kcc.
- No Docker, standalone rar/unrar or bypassing macOS protections. Never open ~/.inkpipe. Synthetic
  data, loopback fake providers and a disposable INKPIPE_DATA_DIR only:
  scratch=$(cd "$(mktemp -d)" && pwd -P); export INKPIPE_DATA_DIR="$scratch/data". Use PORT=0.
- About 15 GB of disk is free. Do not prune shared caches or delete anything you did not create.
  Remove your own temporary directories. Kill only processes you started, by PID.
- Commit locally, using the attribution line your own session gives. Never push,
  merge into blood/wave-2, deploy, or call your work approved.

Lessons from the C5 review (each was a real finding)

- Runtime traps kill the whole server: no unchecked arithmetic, slicing or indexing on untrusted input,
  including replies from providers.
- Handler threads are limited. Anything long-lived needs its own sub-limit, deadlines and cleanup, and
  must not hold a lock during network or socket I/O. Shutdown must stay prompt.
- Every failure gets a visible HTTP response, in API and page form. HEAD has no body.
- Enforce loopback Host and same-origin on every state-changing or sensitive route, as settings and
  convert do. Escape everything from users or providers. Never log or display credentials.
- Tests must not depend on timing: wait for observable conditions. Use real loopback sockets where
  behaviour depends on them, and injectable limits or clocks instead of long sleeps.
- Record only results you observed. Never write that a model reviewed something it did not review.

Style: match the surrounding code. Flat modules, simple design, few comments.

Checks before handing off

`blood/tools/gates.sh quick` runs the checks while you work, and `blood/tools/gates.sh full [LOG_DIR]` is
the evidence for a commit (`make -C blood gates`). Read the script before you rely on it, and add your own
probes. Its header lists the toolchains it needs. Full mode needs a clean tree and runs:

- `blood pkg fetch`, the lockfile diff, `blood --frozen check`, the test child build and `blood --frozen lint`.
- Five consecutive uncached Blood suites, each under `/private/tmp/inkpipe-suite.lock`. Another agent shares
  this Mac: take that lock with `mkdir` around any full suite you run yourself, and remove only your own.
- The server, watcher, HTTP proof, both Wasm builds, both SQLite probes, the native smoke, packaging with
  checksums, the bundle smoke and the forward and dirty-tree guards.
- `bun install --frozen-lockfile`, `bun run format:check`, `bun run lint`, `bun run test`,
  `bun run typecheck` and `git diff --check`. CI enforces the format check on docs too.

During development run only the affected packages (see "Running only some tests" in blood/README.md). Keep
commands quick: run independent checks in parallel without overloading the machine, avoid filesystem-wide
searches, and keep ad hoc scripts to about a minute. Never skip or weaken a check for speed.

Docs: add your row to the current wave's progress table in docs/blood-evidence.md with review "pending",
keep docs/blood-status.md true, update the
relevant READMEs and the rows you cover in compatibility.md. Keep edits to shared docs small, since the
other agents edit them too.

Final report: base and head SHA, files, design summary with limits, acceptance cases with test names, exact
commands and results including failures, gaps and risks, and steps for a browser check. Be candid.

## Added after D1, D2 and Koguchi (each point was a real review finding)

Design: every new page follows docs/design/README.md, blood/web/shell/README.md and the prototype pages. The owner
approved that look. The stylesheet lives in blood/web/shell/assets/; run `blood run inkpipe.embed.main` from blood/
after changing it. assets_data.blood is generated: on a merge conflict, regenerate it, never hand-merge.

- No inline styles or scripts. Content-Security-Policy names exact paths; widen it only for what you serve.
- A page must work without scripts, and at 320 to 1920 px without sideways scrolling, also with 90-character unbroken
  names. Mobile emulation hides overflow, so measure without it. Test day and night, forced colours and keyboard focus.
- Links from other sites get an inert page that contacts no provider and shows no private data.
  Descriptors and slots
- Close every std.sys.Poll, socket, pipe and child on every path. Count /dev/fd around many requests in a test.
- A client that leaves must cancel its provider work and free its slot promptly. Shutdown must not wait for providers.
- Bound provider replies in bytes AND in item count before parsing: 16 MiB of `{}` cost 4.6 GB before that rule.
  Secrets
- Provider credentials reach curl through stdin only: never in arguments, environment, logs, errors or pages, and redact
  them from every provider-supplied field that you display.
  Locks
- Nothing waits on a network, a child or a long SQLite busy timeout while holding the application lock.
  Text
- Outside text can never forge a marker, an id or an attribute. Test with <!--inkpipe:jobs--> in every field.
  CI
- The smoke script, blood/tools/smoke-native.sh, greps page text. Run its steps locally before handing off.
  Tests that assert only CSS rule text prove little: verify those behaviours in headless Chrome and say so.
