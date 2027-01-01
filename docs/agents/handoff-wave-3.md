# Wave 3 handoff, 2026-12-30

**Historical.** The [current state](../blood-status.md) replaces this page. Statements below are as of
when they were written.

The owner moved all remaining migration work from Claude Code to the Codex tab: **Sol at
medium effort implements, a fresh Astra at medium effort reviews**. Read
[the rules](blood-rules.md) and [the plan](../blood-migration.md) first.

## State

| Branch         | Worktree            | State                                                                                                                                                                                                                                                |
| -------------- | ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `blood/wave-2` | the main checkout   | C5, D1–D7, E1, E2, E4, Telegram-only E5 and F1 are integrated. F2 is approved at `ee9a44f723`; fixes for hosted Linux failures are approved at `967af2be33`; hosted CI later passed at `7236609ac2`, completing F2. E3 browser push remains pending. |
| `blood/d3`     | Removed after merge | Copyparty. Astra approved `d73424dc26`. Merged as `5860c0d6a3`.                                                                                                                                                                                      |
| `blood/d4`     | Removed after merge | Komga. Astra approved `4e6f02acc5`. Merged as `736abc4280`.                                                                                                                                                                                          |
| `blood/e5`     | Removed after merge | Astra approved `13cf7de8ef`. Merged as `ea17c15a2e`. Integration checks passed.                                                                                                                                                                      |
| `blood/f1`     | Removed after merge | Astra approved `516b29048f`. Merged as `14aeb78719`. Integration checks passed.                                                                                                                                                                      |

D3 and D4 merged in order. The D4 merge conflict was limited to the migration plan.
`assets_data.blood` is generated: rerun `blood run inkpipe.embed.main` when its source changes.

## Codex integration log

- At `a4f5ecdbf6`, the main checkout and both row worktrees were clean. D3 was at
  `d997fd77b9` and D4 at `a68e29afed`.
- Independent `gpt-6.2-sol` agents at medium effort are handling D3 and D4. Each
  final head awaits review by a fresh `gpt-6.3-astra` at medium effort.
- On the integration checkout, Blood 0.0.25 verified five pinned dependencies
  with `blood pkg fetch`, and `blood --frozen check` passed. The native entry
  points built, both SQLite CI probes and the native server smoke step passed,
  and `bun run test` and `bun run typecheck` exited successfully. This is
  baseline evidence.
- D3 Sol completed the seven follow-ups at
  `433ac186ed141906158a7cff505adc3704d018da`. Its focused run passed 53/53
  after eight expected failures on the old code. Five uncached runs passed
  213/213. Frozen check, lint, test-child, server, watcher, HTTP proof, Wasm,
  SQLite probes, CI smoke, Bun tests (1,132) and typecheck passed. Automatic
  approval rejected the separate `blood pkg fetch` in D3 pending owner
  authorization for pinned dependencies. Frozen checks used the installed
  cache. The owner has since approved fetching dependencies pinned in
  `blood/package.lock` in migration worktrees.
- `gpt-6.3-astra` at medium effort reviewed
  `433ac186ed141906158a7cff505adc3704d018da` and requested changes. Invalid
  UTF-8 could turn into the name of an ordinary file and cause a delete request, and
  duplicate `href` keys could make verification claim absence. Sol corrected
  both at `d73424dc261db691375fefc890396d17ef01902f`. The two regression
  probes failed on the old code and the 29 affected delivery tests passed
  after the fixes. Authorized package fetch verified five dependencies with
  no lockfile change. Sol passed five uncached suites at 215/215 and all other
  required local checks. A fresh `gpt-6.3-astra` at medium effort approved
  `d73424dc261db691375fefc890396d17ef01902f` with independent loopback
  results, N1 and N2 mutation failures, and an uncached 215/215 suite.
- D3 merged locally as `5860c0d6a367c4ec47ff5c558a73cd5848d4d86c`. Its
  post-merge gates passed, including five uncached Blood runs at 215/215,
  1,132 Bun tests and the CI smoke. The plan records the full results.
- D4 Sol completed the requested browser matrix. All 54 healthy covers
  appeared on each run with a single stuck cover. The fourth suite showed a
  flaky provider hit-count assertion. Sol synchronized the test with the
  fixture, retained the exact hit-count assertion, and completed five
  consecutive 225/225 runs at `b56b597b4de9566d78ceb714496181c0b93706e3`.
  Frozen check, lint, builds, smoke, and the Bun gates also passed at that
  head.
- `gpt-6.3-astra` at medium effort reviewed
  `b56b597b4de9566d78ceb714496181c0b93706e3`. Astra reproduced missing
  truncation on repeated final pages and on a listing beyond the aggregate
  byte bound. The browser replay also produced a fourth timeout in a silent
  burst. Sol fixed those cases at `4e6f02acc50afb928347a50c41f1f160684c3888`.
  The regressions failed on the old code. Five uncached suites passed
  227/227 and the browser matrix passed 16/16 after the fix. Frozen check,
  lint, builds, SQLite probes, CI smoke, and Bun gates passed. A fresh
  `gpt-6.3-astra` at medium effort approved that exact SHA after an
  independent uncached 227/227 run, all 16 browser checks, and independent
  loopback pagination and cover checks.
- D4 merged locally as `736abc4280a2456317b0c829466fa65a053826ca`. Five
  post-merge uncached suites passed 247/247. Blood frozen checks, builds,
  both SQLite probes, CI smoke, 1,132 Bun tests, and typecheck passed.
- The owner approved restoring the per-result Save to AllDebrid action in
  Search and Latest for D5, using the approved button style.
- The merged D3 and D4 worktrees were removed and their local branches
  retained. D5 and D6 started in `../inkpipe-blood-d5` and
  `../inkpipe-blood-d6` from `39cf3a0942113357c58e634db8c575e73f3b39bf`,
  each with a separate `gpt-6.2-sol` at medium effort. D5 owns the shared
  download-to-file transport. D6 starts with its provider, API and acceptance
  tests while the owner decides on adapting the prototype dialog copy.
- D5 and D6 share the private file download seam `dc9b067b78`, folder name
  provenance `f01ecf9d46`, and the bounded browser result snapshots
  `9287181dc0c2628b409e652e658fd76d1c4b19a5`. The latter passed 17 targeted
  discovery tests and is on both row branches. Browser forms post a token
  and row index. Provider URLs remain server-side.
- Both rows use the direct shared snapshot handle at
  `ef259a432c5551ea503e1a278c45955a0a57b793`. D5 passed five focused
  acceptance tests, including a real two-archive Rust conversion, shared
  destinations and uncertain uploads.
- `gpt-6.3-astra` at medium effort reviewed D6
  `479786fe5d3e567d8fa446da1dff95e2fad8122c` and requested changes. The
  loopback and Chrome review reproduced a blocked Settings request during
  folder listing, credential leakage from provider fields and file URLs,
  and repeat uploads from resubmitting a review token. Sol is following up.
  D5 and D6 will share atomic admission of a browser review token.
- Shared admission is available on both branches at
  `374ae0db8649dfec807a0eaa27cc42b6e10ba062`. It consumes a token only after
  a successful enqueue. D5 also tracks successful claims for individual
  save actions.
- A fresh `gpt-6.3-astra` at medium effort approved D6
  `4521665845b0d1bf4fcb1a7c42a5f125d780978c`. The independent checks passed
  12/12 focused tests and 36/36 Chrome checks. Loopback replay confirmed
  both delivery slots, cancellation, credential handling, and one upload
  after eight competing submissions. The settings-change regression uses
  an already consumed token, so its assertion cannot isolate the settings
  guard. Astra verified that guard separately with a fresh token.
- D5 Sol passed five uncached suites at 259/259, 1,132 Bun tests,
  typecheck, builds, smoke, and 36 Chrome checks on
  `332430ac0d7f83c5724e593bf69f92c36888e0ad`. A fresh
  `gpt-6.3-astra` at medium effort requested changes at that SHA after
  reproducing cross-origin forwarding of a Prowlarr credential, partial
  registration of accepted batches, and missing KCC skip warnings. Source
  review also found that a failed readiness decode could strand a known
  magnet. Sol is following up.
- D6 Sol passed five uncached runs at 262/262 on the approved
  `4521665845`. Subsequent loopback and Blood probes reproduced partial
  job registration and queued-job loss on shutdown. D6 will adopt the
  same atomic Jobs registration transaction as D5 and get a new review.
- D5 Sol committed the four review fixes at
  `19af3598a6599cd5e460e74983965e9a709f8339`. Recovered logs show five
  259/259 runs, 36 Chrome checks, local builds, smoke, Bun tests and
  typecheck. The logs predate the commit and lack a tree hash. Sol checked
  that file timestamps preceded the runs and that the staged and committed
  trees matched. A fresh `gpt-6.3-astra` at medium effort reproduced a
  remaining leak through the JSON search, save and download routes.
- D6 Sol committed atomic registration at
  `8708a76ceb75ace69f69e7941fd0e7c7bc93d68f`. Five uncached suites passed
  264/264. A fresh `gpt-6.3-astra` at medium effort requested changes after
  reproducing shutdown delays and unfinished jobs under SQLite writer
  contention. The independent suite passed 264/264 and the rollback and
  retry probes passed. Both rows need new reviews before merging.
- The D5 review of `19af3598a6599cd5e460e74983965e9a709f8339` also
  reproduced Enter in the folder field saving an unrelated row on Search
  and Latest. Sol is fixing the default submit action and JSON link handling.
- D5 and D6 reproduced long shutdown delays with a held SQLite writer.
  The shared finalization change `abb8e3cb2fa57cc81e01341513b42cc34e3b285d`
  is on D6 and was cherry-picked onto D5 as `f1d41edaac`. It marks active
  jobs in one transaction after producers join. Startup handles a blocked
  finalization.
- A fresh `gpt-6.3-astra` at medium effort requested changes on D6
  `9024eb4f1d82c647d168dca0b4fcfd6f1104d263`. Under a held writer, shutdown
  took 0.335 s and restart recovered all 64 jobs. Without contention,
  shutdown finalized all 64 jobs in 0.182 s. During normal operation a
  one-second write lock left a download at 50%. Sol is adding bounded
  cancellation-aware retries for both rows. Two full suites ran on this
  superseded D6 candidate and passed 266/266 before Sol stopped the run.
- Both rows now use the same retry implementation, `7d3637b810` on D6
  and `99ea4afbf1` on D5. D6 Sol's candidate
  `d03b950803f44bfb8bcdd95b33a8eccc7281257c` completed both downloads
  under transient contention and recovered all four interrupted rows on
  restart after a 0.333 s shutdown under a held writer. Five uncached
  suites passed 266/266. A fresh `gpt-6.3-astra` at medium effort approved
  `d03b950803f44bfb8bcdd95b33a8eccc7281257c` with an independent 266/266
  suite, both transfers completing after transient SQLite contention and
  all 64 jobs recovered after a 0.425 s shutdown under a blocked writer.
  Persistent contention through both bounded writes can still leave an
  active row until startup recovery. D5 Sol verified Enter on Search
  and Latest submitted the selected row to the download endpoint. D5's
  verified Sol-authored diff was committed, without edits by the integrator,
  as `3c3d6df984618adfedb7f492e5bca4471e36a119`. The branch smoke first used a
  missing converter under the sibling checkout, then passed with the existing
  main-checkout converter. A fresh `gpt-6.3-astra` at medium effort approved
  that SHA after independent 261/261, browser, API and shutdown results.
  D5 merged as `4c3ff378054bc5fc714fe5e9476dd1be6b3b97cc`. All five
  post-merge runs passed 261/261, and builds, SQLite probes, CI smoke, Bun
  tests (1,132) and typecheck passed. D6 integration is next.

- D6 merged as `9fcdd7b24046d7208dd6e2cedd00bd827dc5032e`. A fresh
  `gpt-6.3-astra` at medium effort requested changes on that merge.
  The integration fix `4f3506dbe82c3260d22587a606755eb9175ed893` moved
  remote cleanup after both workers join and restored shutdown finalization
  in both affected D5 fixtures. A fresh `gpt-6.3-astra` at medium effort
  approved the exact fix with 6/6 focused tests and a two-worker native
  shutdown and recovery probe. Five post-merge runs passed 274/274, and
  all local builds, smoke, Bun tests (1,132) and typecheck passed. The D6
  worktree was removed and its branch retained.
- D7 started in `../inkpipe-blood-d7` from
  `938c0068d9a8bb33bff5541230d7f65eb4f9b0b0` with `gpt-6.2-sol` at medium
  effort. The owner approved Telegram-only E5 for now. E3 stays blocked and
  the two-channel acceptance case remains pending.
- The owner approved a Delete watch control with inline confirmation in
  the existing style for E1, and a Send test message button in Telegram
  Settings for E4.
- The owner accepted keeping the Telegram test result in Settings. The
  response reloads the saved settings and clears unsaved form edits.
- D7 Sol's first candidate `43401f035fa34924de10af400cbc0b925056c54f`
  passed five 277/277 suites and the D7 browser, live Jobs and stress
  checks. A fresh `gpt-6.3-astra` at medium effort requested changes
  after finding that truncation could leave part of a configured
  credential in a long Komga match label. The independent suite also
  passed 277/277. Sol's fix `bae46aff2bc5f7cfb644ac909eb640d202993651`
  passed five 278/278 runs and the browser boundary check. A fresh
  `gpt-6.3-astra` at medium effort approved that exact SHA after 7/7 focused
  tests and independent loopback checks. D7 merged as
  `b2b3caaeb5aa90415e3d1859747519087af03863`. Five 278/278 suites and the
  full local build, SQLite probes, CI smoke and Bun gates passed. The D7
  worktree was removed and its branch retained.
- E1 started in `../inkpipe-blood-e1` from
  `d428d70812fb6df1ac2a655381bc4625c29588da` with `gpt-6.2-sol` at medium
  effort. E2 and E4 follow the approved E1 merge.
- E1 Sol committed `d72bd274ca58eda2c530018a9ad70f3a5cd27767`. Five
  uncached suites passed 284/284, and Chrome passed 53 checks. A fresh
  `gpt-6.3-astra` at medium effort requested changes after reproducing
  credential retention in alert GUIDs and download links following
  Prowlarr settings rotation, as well as a malformed magnet taking
  precedence over a valid torrent link. Sol is following up. The owner
  chose to keep the existing schema and omit protected torrent fallbacks
  from stored alerts. Preserve legacy deduplication identities in storage.
- E1 Sol fixed both findings in `3f6da3c9af3e67d5a36247e7c744edc4a1816ddc`.
  Five 287/287 uncached runs, 53 Chrome checks and all other local gates
  passed after correcting the TLS fixture's OpenSSL path and a stale CDP
  node in the browser harness. Fresh `gpt-6.3-astra` at medium effort
  approved after 8/8 focused tests and independent loopback checks. E1
  merged as `11282c3eeba101a852a6fe584b1a258888c7cc1d` and passed five
  post-merge 287/287 suites, builds, SQLite probes, CI smoke and Bun gates.
  The merged E1 worktree was removed and its branch retained. E2 and E4
  are active in `../inkpipe-blood-e2` and `../inkpipe-blood-e4`.
- E2 Sol's final candidate `dcdc73c07fc3e3fe3bc8e37986d720bc783cfa85`
  passed five 289/289 uncached suites and all local gates. A fresh
  `gpt-6.3-astra` at medium effort approved that exact SHA after checking
  lint, races with manual triggers and native watcher shutdown. The
  earlier `be827a766fb7391c3ff6ca7d6dbd1d71da422954` needed lint fixes.
  E2 merged as `44dc7ad1850dfd19692eae11f07a6fc8d777c510`; integration
  checks passed, including five uncached suites at 289/289, both Wasm
  builds, SQLite probes, CI smoke, 1,132 Bun tests and typecheck. The
  merged worktree was removed and the E2 branch retained.
- E4 `06801ed1436f9eff4fef2b646468653f5aaaa15b` passed the independent
  focused tests and process lock probe. The `gpt-6.3-astra` review at
  medium effort requested changes after confirming Send test message
  reloads Settings and clears unsaved edits with scripts disabled. The
  owner chose to keep the result in Settings and accept this behavior.
  Sol also adjusted the CI fixture to keep the poller off external
  Telegram during smoke. A fresh `gpt-6.3-astra` at medium effort
  approved exact `d1d98fdb7e55f224e1340f396befd80fceb65817` after 6/6
  focused tests and a synthetic smoke run. The interrupted fifth full
  suite, CI smoke and Bun gates passed on resumption. All five full
  runs passed 293/293. The interrupted runner left an empty suite lock,
  which was removed after an approved check found no active runner.
- E4 merged as `2194f3470dfe0ccffda246a5e124f6c464a1511b`. Five
  post-merge runs passed 295/295, plus frozen checks, native and Wasm
  builds, SQLite probes, CI smoke with external Telegram disabled, and
  Bun tests (1,132) and typecheck. The E4 worktree was removed and its
  branch retained. Telegram-only E5 is next.
- For E5 the owner approved refreshing the watch's Prowlarr results and
  requiring the same release with a current usable link before acting
  on an alert. Use the private deduplication identity to match, and keep
  the legacy schema.
- `gpt-6.2-sol` at medium effort started Telegram-only E5 in
  `../inkpipe-blood-e5` on `blood/e5` at base
  `0ddd41b7c6d62a64ee948b363232b05369289629`. The owner confirmed that
  watch alerts without a safely stored link keep the prototype's hidden
  web actions.
- `gpt-6.3-astra` at medium effort requested changes at
  `a51301fa85602f9d2b9038c85424eb3a85778659`. The independent native
  fixture passed the scheduled/manual race, Telegram save and pause,
  replay after restart, and same-release deduplication. Frozen check,
  20/20 focused tests, and Chrome at 320, 390, 768, and 1440 px passed.
  Astra reproduced wrong-release saves with lossy GUIDs, upload-root
  delivery from a typed `%2F` folder, and a stale Telegram overflow
  summary after the alerts were read. Frozen lint failed on three
  `silent_catch` warnings. Sol is correcting the findings. A fresh
  review and complete checks are required on the corrected head.
- A fresh `gpt-6.3-astra` at medium effort reviewed
  `750c1ed5234f758332f9187a2798f55eccc699a2`. Frozen check and lint,
  142 focused tests, both native Milestone 3 runs, and five Chrome widths
  passed. The four previous findings were resolved. Astra requested
  changes after reproducing that the first successful Telegram action
  paused the watch and disabled actions on its other unread releases.
  Sol is restoring those actions while preserving per-alert replay checks.
- A fresh `gpt-6.3-astra` at medium effort approved exact
  `13cf7de8efde750ad2f78445548c968fd043755c`. Frozen check and lint,
  142/142 focused tests, and Chrome at 320, 390, 768, and 1440 px passed.
  Two native Milestone 3 runs had different race winners. Each produced
  one insert, send, and save, preserved pause through restart, and
  suppressed replay and repeat matches. A separate probe verified
  distinct unread actions after auto-pause and stale settings rejection.
  The full implementation gates passed, including five uncached Blood runs
  at 299/299, native and Wasm builds, SQLite probes, CI smoke, 1,132 Bun tests
  and typecheck.
- E5 merged locally as `ea17c15a2e6e762cabae966412830f8bdaf2f83e`. Five
  locked uncached runs passed 299/299. Frozen check and lint, native and Wasm
  builds, SQLite probes, CI smoke, 1,132 Bun tests and typecheck passed. The
  merge also passed the native Telegram Milestone 3 and four Chrome widths.
  The clean E5 worktree was removed and its branch retained. The approved
  Wave 4 work is complete. E3 browser push and two-channel acceptance remain
  pending.
- The owner approved F1. `gpt-6.2-sol` at medium effort started F1 on
  `blood/f1` in `../inkpipe-blood-f1` from
  `d47362825e66fbfaed4804026272f59370f53129`. The next Wave 5 rows still
  require separate owner approval.
- For F1 the owner approved direct-URL `/docs` and development-only `/debug`
  in the existing shell, with no navigation changes. The debug page can run
  a fixed set of read-only requests that expose no credentials and contact
  no providers.
- Sol committed F1 at `b769a0639ee51b2ed666b89f915c2c63e064ffcd`. The
  first uncached suite passed 302/305. Two conversion tests depended on
  raw request paths in logs and one delivery test expected a private
  directory path. The initial `gpt-6.3-astra` review at medium effort
  reported three lint failures and OpenAPI discrepancies, including
  empty download batches, omitted errors and missing response schemas.
  The session ended before a final verdict. Sol resumed from the saved
  edits. The corrected head needs all gates and a fresh Astra review.
- A fresh `gpt-6.3-astra` at medium effort reviewed
  `57af7e9ecd968a9484034230aa14e0ca822ae8b0`. Frozen check and lint,
  169/169 focused tests, 30 Chrome layouts and native loopback telemetry
  checks passed. The previous findings were resolved. Astra requested
  changes after reproducing an undocumented 409 when a watch changes
  during a trigger and missing request logs and metrics for three
  rejected conversion requests. Sol is correcting those cases.
- At `e81587b233e1e807f773991a839f8dfd8b391176`, a fresh
  `gpt-6.3-astra` at medium effort verified the earlier fixes, passed
  170/170 focused tests and checked 54 Chrome layouts. Astra requested
  changes after a third watch trigger on a saturated lane returned 403
  for a foreign origin while stderr and OTLP recorded 503. Sol is
  correcting the recorded status and testing local and foreign requests.
- A fresh `gpt-6.3-astra` at medium effort approved
  `516b29048f1f50760f4179cabc41da20958303da` after 170/170 focused
  tests, frozen check and lint, native probes, 54 Chrome layouts and
  18 accessibility checks. Saturated requests recorded the actual 403
  and 503 once each across stderr, OTLP logs and spans. The two held
  requests returned 409 after the query changed. Astra checked all 37
  legacy operations, including the three deferred push operations.
  Five locked, uncached implementation suites passed 306/306. Bun
  passed 1,132 tests and typecheck. Both Wasm artifacts were verified
  and the integrator reran both SQLite probes, the native builds and
  CI smoke after the implementation session was interrupted.
- F1 merged locally as `14aeb787196f3510600367412bc93f7e0318315e`. The
  merged native probes verified both process identities and three OTLP
  signals, no traffic with export unset, absence of fixture secrets,
  production debug exclusion and prompt shutdown with a stalled sink.
  Chrome passed 54 script-disabled layouts and keyboard submission.
  Five post-merge uncached suites passed 306/306. Frozen check and lint,
  builds, SQLite probes, CI smoke, 1,132 Bun tests and typecheck passed.
  The clean F1 worktree was removed and its branch retained.
- The owner approved F2 directly on `blood/wave-2` and declined a
  separate branch. `gpt-6.2-sol` at medium effort started F2 from
  `a6540e63c2147bcf5fae27643bbad316167f1cb5`. Independent Astra review
  and local gates are pending. Hosted Linux CI still requires a run.
  F3 and F4 require separate owner approval.
- The Codex session stopped during the F2 gates. The owner then assigned
  the work to a Claude Sonnet implementer with a Claude Opus reviewer.
  Sonnet 5.6 finished the implementation on `blood/wave-2` from
  `5d5f4ea56c`. From reading the units and workflow it fixed the CI data
  directory under `/tmp` (hidden by `PrivateTmp`), two CI stop and
  readiness races, the socket unit's default ordering and packaging from a
  dirty tree. None of the Linux behaviour has run.
- Sonnet committed F2 as `c25db9401de555d5731290462be1412045b24db0`.
  On that commit five locked, uncached suites passed 306/306, and all other
  local gates passed. Logs are in `/private/tmp/inkpipe-f2-final.m8BsYL`
  (temporary). A Host and Origin probe first failed on its own malformed
  form and passed once corrected.
- A fresh Claude Opus at medium effort approved exactly `c25db9401d` after an
  independent 306/306 suite, native builds, SQLite probes, both smokes,
  failure scenarios and the Bun gates. Logs are in
  `/private/tmp/inkpipe-f2-review.qG77O8` (temporary). It reported no
  blocking findings and six others, listed with the remaining gaps in
  [the plan](../blood-evidence.md#wave-5-progress). Correct the backup
  runbook before F3 uses it.
- Next: the owner decides on a push or PR to run hosted Linux CI, and on LAN
  or public exposure. F3, F4 and E3 have not started and need approval.
- With the owner's approval, Claude Sonnet 5.6 fixed the six findings of the
  `c25db9401d` review. The plan lists each one. A second
  fresh Claude Opus at medium effort approved exactly
  `ee9a44f723a48ad09aa319b2aba34a4a054c2526` after its own 306/306 suite,
  native builds, probes, both smokes, runbook failure cases and Bun gates.
  Its five non-blocking findings are in the plan. Hosted Linux CI is pending.
  Decide the restart policy before F4 cutover.
- The owner approved pushing `blood/wave-2` and opening a pull request to run
  hosted CI. Merging, deployment, F3, F4 and E3 still need approval.
- Hosted CI ran on PR 6 at `899f9d23d9`. Linux artifacts and Tests passed;
  Blood workspace failed two tests. Claude Sonnet 5.6 fixed both (connection
  admission in `features/convert/server.blood`; descriptor accounting in
  `app/server/komga_tests.blood`). A fresh Claude Opus at medium effort returned
  revise at `c0bcbd1862` for the tests and documents. A second one approved
  the corrections at `967af2be33`, with three open notes in the plan. The
  hosted 503 was not reproduced on macOS. Next: push and read hosted CI. See
  [the plan](../blood-evidence.md#wave-5-progress).

## D3 resolution

Reviews: Opus approved the seam `7e3eadaf49`, `12e459cd7d` and `e43fea033c`, and approved
`98c86642b8` with minor findings. Those were fixed in `d70e444882` and `d997fd77b9`. GPT-6.2 Sol
then read `d997fd77b9` without being able to run it, and asked for changes. Sol
implemented items 1 to 7 in the candidate listed above. Paths are in
`blood/features/delivery/`.

At `d997fd77b9`: frozen check, lint and all builds pass, and two uncached suites gave 212/212; a third
was stopped, not failed. The Bun checks and the smoke steps last passed at `8948f04862`. Run the
complete list on the final head. The D3 review column of the plan needs the reviews above.

1. After a delete, a listing with an unusable entry (`{"dirs":[{}],"files":[],"perms":["read"]}`)
   counts as "gone". Treat it as "could not be checked".
2. `delivery_message` for `MayBeStored` must say, in every branch, to look before trying again. The
   5xx branch does not. The file may be outside the requested folder.
3. A size mismatch is `Failed`, but something was stored: make it `MayBeStored`, with wording that
   also fits when more bytes were stored than sent.
4. A local path that `http_upload` refuses, such as a relative one, is reported as "check the
   Copyparty address and password". Name the file problem instead.
5. The `discard_folder` comment and README promise that other people's additions stay. The real
   guarantee: visible content stays; at most one file that the listing did not show, or that
   arrived after it, can be lost.
6. The rescan after mkdir answers 403 for every account without admin rights. Do not log that case.
7. README: replace "never tried on a real Copyparty" with the results below.

Accepted, do not change: explicit deletion checks the name and deletes in two requests; a failed
listing after an explicit delete still reports success and logs; passwords under 12 characters are
not redacted from folder names; the sweep relies on the private data directory.

Nobody has yet undone the fixes for N2, N3, N5 and `lim=1` to see their tests fail. The final
reviewer should.

### Tried on a real Copyparty 1.20.29 (macOS, loopback, made-up files)

The owner approved one download for this test. The program is deleted afterwards; ask again before
downloading it another time. A Blood probe called the public delivery API at `d997fd77b9`, and
every answer matched the files on disk.

- mkdir gives 201, or 405 for an existing folder. The rescan gives 403 without admin rights.
- A taken file name is stored as `<name>-<time>-<random>.<ext>`. A folder with the file's name gets
  `put-<time>-<random>.bin` inside it. `rotf` files under a dated folder. `Elsewhere` and `renamed`
  were right each time. A 20 MB upload was identical.
- A PUT into a missing folder creates it. A cut PUT leaves a partial file under its real name.
- `lim=1`: an empty folder goes; one hidden file goes with its folder; of two, one goes and the
  folder stays; empty subfolders go too. `lim=0` does not limit. `lim=-1` removes nothing.
- With `--uqe`, a folder named `.uqe/<base64 of ls&delete>/x` deleted the whole upload folder. Only
  the exact spelling `/.uqe/` works, not `%2euqe` or `.UQE`. Inkpipe now refuses it.
- No password in Copyparty's or Inkpipe's log.
- Not tried: names that are not UTF-8 (APFS refuses them), `--up-site`, Linux, Windows.

## D4 resolution

Opus reviewed `8c188d77ed`: revise. The major finding was that one stuck cover blanked the healthy
ones. The implementer addressed every finding in `10e8db92d0` and set the lanes to covers 3 running +
3 waiting and pages 1 + 1 in `a68e29afed`. The earlier browser and test results below preceded the follow-ups in the integration log.

The implementer's results at `a68e29afed`: five consecutive uncached suites of 225/225, frozen check,
lint, all builds, `bun run test`, typecheck and the smoke steps pass. Each of the ten behaviours that
the reviewer found untested, and the parts of `cover_health.blood`, were undone and a test failed. Only
"an answer ends the quiet period" is caught by the unit test alone. In Chrome, 60 covers with 5
deliberately missing: no healthy cover refused, fast (0.6 s) or at 1.5 s each (31.2 s).

1. The two missing browser cases were measured: a silent Komga, and one stuck cover among healthy ones
   at 0, 0.5 and 1 s, also after a reload with and without cache. One stuck cover must cost one cover.
   The scripts are in `/private/tmp/claude-501/s/120845865046/scratchpad/d4/` while that directory
   lasts: `python3 fake.py`, then `python3 -u cdp.py run6.py`. The mode file takes `stuck:<delay>`.
2. The plan records the results.
3. Astra reviewed the new head, and it merged after D3.

Checked in headless Chrome at `8c188d77ed`: it matches the prototype, no sideways scroll from 320 to
1440 px with 90-character names, lowest contrast 6.3:1, other pages answered in 6 ms during slow
covers, the key is in no page or log.

## After D3 and D4

- D5, D6, D7, then Wave 4, in the plan's order. **D5** must identify the shown result list on the
  server, because `downloadUrl` carries the Prowlarr key. The HTTP client has no download-to-file
  call yet. D5 and D6 run as jobs, not as long requests: 47 of 48 handlers and all 14 lane places
  are spoken for. Never retry a `MayBeStored` upload by itself. The picker gets no list when
  `Listing.readable` is false. Producers must be joined before `close_lock`.
- Preserve the source of picker names when its listing is unavailable. A typed
  literal such as `%2F` must stay typed even when the picker cannot determine
  whether it is new. Passing that value as a listed name would target the upload
  root.
- Ask the owner about: anything visible that the prototype does not show, browser push (E3 is
  blocked), and every Wave 5 row. Linux and hosted CI had not run then, because nothing was pushed.

## Owner's standing constraints

Commits stay local: no push, deploy or retirement of the Bun app. Synthetic data only, never
`~/.inkpipe`. No Docker, no handwritten JavaScript or TypeScript, no standalone rar or unrar. Reuse
`blood/dist/bin/kcc-rust` by absolute path and keep it (sha256 `7b53146f…`). Disk space is limited.
The design is approved as it is. No one approves their own work.

The demo at `http://127.0.0.1:4190` (fake Prowlarr on 3031) belongs to the owner's session. Leave it
running and use other ports.
