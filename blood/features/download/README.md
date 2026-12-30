# AllDebrid downloads

Search and Latest can save one torrent to AllDebrid or start a batch for
Copyparty. The page uses native form submissions. Each form names a retained
result list and its rendered row numbers. It sends neither provider URLs nor
credentials. The last eight lists live for ten minutes and contain at most
512 displayed releases each. An expired token or an unavailable row gives an
error without asking a provider. A retained list admits one browser batch and
one save per release. Invalid forms, unavailable job storage, and a full
queue leave the batch available to submit again. A repeated submission of
accepted work is rejected. The result list also retains the folder options
it showed. An unreadable Copyparty listing leaves the typed folder
input available. Enter in that field submits the batch. Browser and API
torrent URLs may carry a Prowlarr credential only at the configured Prowlarr
origin. Inkpipe does not follow redirects.

## HTTP

- `POST /api/alldebrid/save-magnet` takes nullable `magnetUrl` and `downloadUrl`
  and returns `{id,ready}`. It sends a magnet directly, or fetches a bounded
  torrent and posts it as `files[]`. Save leaves the magnet on AllDebrid and
  creates neither a job nor a local transfer file.
- `POST /api/download` takes `{items,subfolder?,newFolder?}` and returns
  `{started}` after reserving a queue place and committing all job records in
  one transaction. The explicit `newFolder` flag
  determines how the API encodes `subfolder`. The browser retains typed and
  listed names separately, even when it could not list the folder. Both paths
  create a new destination once, before transferring any books. An existing
  folder is accepted. A folder stays available to siblings and other clients.
- Both endpoints require a loopback host and a same-origin request. They take
  JSON, with a 64 KiB request body limit. Browser save shares Discovery's four
  provider slots. A batch has at most 16 jobs and there are four places for
  batches, including the batch the worker is running. Full intake returns 503.
  Accepted jobs appear in Jobs. A busy producer update retries for up to five
  seconds in 250 ms SQLite waits, checking cancellation between attempts.
  After all producers join, the owner marks
  unfinished jobs as failed in one transaction with a 250 ms SQLite busy
  timeout. After an interruption or blocked shutdown write, the next owner
  retries recovery before accepting new work.

## Worker

A background worker takes a registered batch. It saves
and polls magnets at three-second intervals, up to ten minutes, bounds provider
JSON by size and shape, and streams up to 4 GiB of files per job into private
storage. A job accepts at most 64 file links. The importer downloads only URLs
returned by link unlock. Production file URLs require HTTPS. Curl receives
URLs and headers on stdin and follows no redirects. Raw provider replies and
credentials are excluded from job errors and server logs.

Existing EPUBs bypass conversion. Otherwise the worker sends CBZ, CBR, ZIP and
RAR through the same serial Rust KCC queue as manual Convert. It uses the
validated reported output and can deliver both EPUB/KEPUB and explicit CBZ.
Rust KCC skipped-page counts appear in the job result and server log.
A raw PDF can be delivered when there is no EPUB or archive. Jobs started by
JSON clients without configured Copyparty retain the legacy skip-delivery
behavior. The browser asks for Copyparty before starting a delivery.

Each PUT is attempted once. An uncertain reply tells the user to check
Copyparty before retrying. A job removes its private files and attempts to
delete its known magnet on either outcome. If shutdown interrupts the active
operation, a final bounded request tries to delete the known magnet after the
worker joins. A provider failure can leave a magnet that only the user or
provider can remove. The jobs lock is released after workers join.

Synthetic integration tests in `app/server/download_tests.blood` cover origin
protection, credential filtering in both discovery responses and both
submission endpoints, both save inputs, anonymous form fields, replay, jobs lock
ownership, rollback after a rejected insert, existing EPUB, and two jobs
sharing a new literal folder. They also verify that orderly shutdown ends
all accepted jobs, a blocked write leaves both jobs for restart recovery,
and malformed readiness still triggers magnet cleanup. With
`INKPIPE_KCC_TEST_BINARY` set, the
suite also feeds real archives through Rust KCC, checks the polling interval,
and exercises provider, partial file, and conversion failures.
