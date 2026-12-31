# Blood migration: current state

Read this first. As of 2026-12-31. The plan is in [blood-migration.md](blood-migration.md), and the
log behind every row below is in [blood-evidence.md](blood-evidence.md).

**Bun is still the active runtime.** Use the legacy app for normal work.

## Done

- C1 to C5, D1 to D7, E1, E2, E4, Telegram-only E5 and F1 are merged into `blood/wave-2`, each with an
  independent review recorded in the evidence.
- F2 (Linux artifacts, systemd units, backup and restore runbook) is on the same branch. Approved
  `c25db9401d` (code and local macOS evidence), `ee9a44f723` (that review's fixes) and `967af2be33`
  (fixes for the first hosted Linux failures).
- Hosted CI on `7719f5aa77`: Blood workspace passed in pull request run 53003328651 (308/308, and its
  later steps passed on Linux for the first time) and failed one Komga test in push run 53003324117
  (307/308). Linux artifacts passed on both architectures (run 53003328681), the amd64 smoke job
  taking 9 min 27 s of its 10-minute limit, spent on apt. Tests passed (run 53003328607).
- A follow-up after an audit, ending at `3d7c48962c`: the Telegram poller retries and logs;
  connection admission and its queue come from one number; a gate script, a CI cache for the
  converter, the htmx files in the bundle, and these documents. A review returned **revise**.
- Its fixes, **not yet run on hosted CI**. Reviews found no fault in the product code at
  `ad108446de` and approved the gate script at `b1bef7c9d4`, where the full gate passed: leaving a library page no longer refuses
  the next page's covers; the gates fail when the tree changes under them and stop their processes before
  releasing the suite lock (one gap is listed below); the converter cache key includes the build recipe.

## Branch and pull request

`blood/wave-2`, [PR 6](https://github.com/DCKT/Inkpipe/pull/6) into `main`. `git log` is the record.

## Open

F2 is complete when the hosted runs pass on the reviewed follow-up. Then:

- E3 browser push, and the two-channel acceptance case that needs it.
- F3 rehearsal of cutover and rollback, then F4.
- Restart policy for real use (the units have none; legacy Compose uses `unless-stopped`).
- A distinct user for `inkpipe-blood.service`: `DynamicUser=yes` resolves to the static account.
- LAN or public exposure. Until decided, ingress stays on loopback.
- Wasm UI architecture: Blood's canvas toolkit, or Blood Wasm driving the DOM.
- Wasm UI: whether a small handwritten JavaScript bridge is allowed. Today none is.
- Never run: the runbook on a real Ubuntu host, GNU tar in the backup steps, a real telemetry
  collector.

Smaller findings from reviews, none blocking:

- Interrupting `gates.sh` during a suite can leave a test process running after the lock is released.
  Check for leftovers before the next run. To be fixed before the Blood upgrade.
- `wait_closed` in the CI lifecycle check passes if `ss` itself fails.
- `systemd-analyze verify` can exit 0 despite warnings. The start and restart checks carry the proof.
- Interrupting the backup block in zsh leaves a private `.partial.` directory.
- The crowd admission test detects steady slot leaks, not rare ones.
- Every library page reads the whole Komga series list. Read `elapsedMs` for `/komga` in the F3
  rehearsal logs before considering a cache.

Trade-off to know: CI no longer runs on branch pushes, only on pull requests and `main`. The second
run per commit was what exposed the latest flaky test. A cached converter also skips KCC's own tests
until the source, `blood/Makefile`, Rust version, runner image or architecture changes. Release artifacts are always
built from source.

## Owner decisions

- **2026-12-31: a full WebAssembly UI, seamless and fast.** Not started. The shipped UI is
  server-rendered HTML.
- 2026-12-31: upgrade Blood to 0.0.28, after this batch is reviewed and pushed. Not started.
- 2026-12-31: ship htmx until the new UI replaces it.
- 2026-12-31: cache the converter in CI tests only.
- 2026-12-31: the owner suggested [blood-web](https://github.com/anomalyco/blood-web) as
  inspiration for the UI. After the upgrade, a Search and Jobs prototype with it, pinned to one
  commit, is planned. The switch of the whole UI is decided after the prototype.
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
- [Design](design/README.md)
