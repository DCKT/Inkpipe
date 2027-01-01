# Blood migration: current state

Read this first. As of 2027-01-01. The plan is in [blood-migration.md](blood-migration.md), and the
log behind every row below is in [blood-evidence.md](blood-evidence.md).

**Bun is still the active runtime.** Use the legacy app for normal work.

## Paused

The owner paused the project on 2027-01-01, after the Wasm prototype. Nothing is half done. To resume:

1. Try the prototype: `make -C blood run-reader`, then `http://127.0.0.1:3000/search`.
2. Recommended next step, not started: compress responses. It helps today's pages too.
3. Then decide on the whole UI ([questions](blood-wasm-ui.md#for-the-owner)), and on the items under
   [Open](#open).

## Done

- C1 to C5, D1 to D7, E1, E2, E4, Telegram-only E5 and F1 are merged into `blood/wave-2`, each with an
  independent review recorded in the evidence.
- F2 (Linux artifacts, systemd units, backup and restore runbook) is on the same branch. Approved
  `c25db9401d` (code and local macOS evidence), `ee9a44f723` (that review's fixes) and `967af2be33`
  (fixes for the first hosted Linux failures).
- Hosted CI on `7719f5aa77` passed except one Komga test in the push run. A follow-up after an audit
  was returned twice and fixed: the Telegram poller retries and logs; connection admission and its
  queue come from one number; leaving a library page no longer refuses the next page's covers; a gate
  script, which fails when the tree changes under it; a CI cache for the converter; the htmx files in
  the bundle; these documents.
- **F2 is complete** at `7236609ac2`, where the hosted runs passed on the reviewed follow-up:
  Blood workspace (run 53047644410, 314/314 on Linux amd64 and every later step), Blood Linux artifacts
  (run 53047644412, build, packaged smoke and systemd lifecycle on amd64 and arm64; smoke jobs 11 s and
  14 s) and Tests (run 53047644447). The converter cache missed there, built and tested from source and
  saved; a cache hit has not been seen.

- **Blood 0.0.28** is pinned (the tools select it by name, since the Mac's default may differ), reviewed at `80cfc2da98` and passed hosted CI at `6d0523e87d`: Blood
  workspace (run 53128874969, 316/316 and every later step, with the first converter cache hit),
  Linux artifacts on both architectures (run 53128874980) and Tests (run 53128874966). See
  [the evidence](blood-evidence.md#blood-0028-upgrade).

## Since then, on the same branch

- Its first full gate failed one cover test and the second passed on the same commit. A
  weakness in the test's fake Komga was fixed in `6957944498`. The original cause is not proven: the
  Mac slept through most of that suite, and a pause of several seconds still fails the test. Keep the
  Mac awake for a gate (`caffeinate -i`). `gates.sh` now does that on macOS, though closing the
  lid still sleeps it.
- The cover gate now waits for four timeouts, so three slow covers or one Komga pause cost only
  those covers. Reviewed at `ca1d07e433`: no defect in the product change, one test that depended on
  timing, since fixed. Approved at `f8976ebc71`, where hosted CI passed: Blood workspace (run
  53136869245, 318/318 on Linux amd64), Tests (run 53136869288) and Linux artifacts on both
  architectures (run 53136869320).

- The [Wasm reader prototype](blood-wasm-ui.md) (Search and Jobs, off unless `INKPIPE_WASM_UI=1`) is
  approved at `a8460afb5d` and pushed. Hosted CI passed there: Blood workspace (run 53160132046, 341/341 on Linux amd64), Tests (run 53160131973) and Linux artifacts (run 53160132000: the reader build, then build and smoke on amd64 and arm64).

## Branch and pull request

`blood/wave-2`, [PR 6](https://github.com/DCKT/Inkpipe/pull/6) into `main`, still a draft and unmerged.
`git log` is the record.

## Open

Not started and not approved:

- E3 browser push, and the two-channel acceptance case that needs it.
- F3 rehearsal of cutover and rollback, then F4.
- Restart policy for real use (the units have none; legacy Compose uses `unless-stopped`).
- A distinct user for `inkpipe-blood.service`: `DynamicUser=yes` resolves to the static account.
- LAN or public exposure. Until decided, ingress stays on loopback.
- Wasm UI: whether the whole UI moves to blood-web, after the [prototype](blood-wasm-ui.md). Recovery
  after a Wasm trap needs upstream or handwritten JavaScript.
- Wasm UI: whether a small handwritten JavaScript bridge is allowed. Today none is.
- Never run: the runbook on a real Ubuntu host, GNU tar in the backup steps, a real telemetry
  collector, `gates.sh` interruption on Linux.

Smaller findings from reviews, none blocking:

- Interrupting `gates.sh` cannot reach a process in a group of its own whose parent already exited. A
  runner that catches TERM, starts such a group and exits leaves a process after the lock is released
  (6 of 6 with a stub; never with the real Blood runner in 27 interruptions).
- `wait_closed` in the CI lifecycle check passes if `ss` itself fails.
- `systemd-analyze verify` can exit 0 despite warnings. The start and restart checks carry the proof.
- Interrupting the backup block in zsh leaves a private `.partial.` directory.
- The crowd admission test detects steady slot leaks, not rare ones.
- A cover that takes more than 8 s is not asked for again for 5 minutes, even if Komga has
  recovered. Four such covers with no answer between them, or a Komga pause over about 16 s, leave
  the rest of a library page blank until it is reloaded 10 s later.
- Every library page reads the whole Komga series list. Read `elapsedMs` for `/komga` in the F3
  rehearsal logs before considering a cache.

Trade-off to know: CI no longer runs on branch pushes, only on pull requests and `main`. The second
run per commit was what exposed the latest flaky test. A cached converter also skips KCC's own tests
until the source, `blood/Makefile`, Rust version, runner image or architecture changes. Release artifacts are always
built from source.

## Owner decisions

- 2027-01-01: keep only really useful Bun tests. One compact title test covers the cleaning and
  case gaps left by the cleanup. `formatSize` and `formatRelativeTime` stay untested.
- **2026-12-31: a full WebAssembly UI, seamless and fast.** Only the Search and Jobs prototype exists.
  The shipped UI is server-rendered HTML.
- 2026-12-31: upgrade Blood to 0.0.28. Done and reviewed.
- 2026-12-31: ship htmx until the new UI replaces it.
- 2026-12-31: cache the converter in CI tests only.
- 2026-12-31: the owner suggested [blood-web](https://github.com/anomalyco/blood-web) as
  inspiration for the UI. After the upgrade, a Search and Jobs prototype with it, pinned to one
  commit, is to be tried first ([built and approved](blood-wasm-ui.md)). The switch of the whole UI
  is decided after it.
- Ship the three unmodified htmx releases in the bundle. They are in `blood/release/assets`, so that
  packaging stays offline and reproducible.
- Release artifacts build the converter from source.
- E5 is Telegram only for now.
- F2 work goes directly on `blood/wave-2`: no separate branch or worktree.
- Models: the owner accepted Claude implementers with a fresh Claude Opus reviewer in place of Sol and
  Astra. Ask before substituting another.
- Evidence needs five consecutive uncached Blood suites. No one approves their own work.

## Limits

- No push, deployment or retirement of the Bun app without the owner.
- Synthetic data and a disposable `INKPIPE_DATA_DIR` only. Never open `~/.inkpipe`.
- No Docker, standalone `rar` or `unrar`, or handwritten JavaScript or TypeScript.
- No changes under `packages/`, `repos/`, `blood/vendor/kcc` or `../kcc`. Keep
  `blood/dist/bin/kcc-rust`.
- Host and Origin checks stay on every state-changing or sensitive route.
- The demo on 4190 and its fake on 3031 belong to the owner's session.

## Gates

```sh
make -C blood gates MODE=quick   # while working
make -C blood gates              # full evidence, on a clean tree
make -C blood run                # the app, with a disposable data directory
```

[tools/gates.sh](../blood/tools/gates.sh) lists the toolchains the full run needs. It takes
`/private/tmp/inkpipe-suite.lock` around each suite.

## Links

- [Rules for implementers and reviewers](agents/blood-rules.md)
- [Blood README](../blood/README.md), [release runbook](../blood/release/README.md)
- [Compatibility matrix](../blood/fixtures/legacy/compatibility.md)
- [Wave 3 handoff](agents/handoff-wave-3.md) (historical, with earlier review history)
- [Wasm reader prototype](blood-wasm-ui.md)
- [Design](design/README.md)
