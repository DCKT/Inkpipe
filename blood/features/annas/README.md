# Anna’s Archive

Choose **Anna’s Archive** in the **Source** field on Search. Select results, then
choose **Download…**. The resulting page shows the Copyparty folder controls
when Copyparty is configured. **Start download** sends the batch to Jobs. Both
forms work with scripting disabled.

`GET /annas-archive` opens the same search with the archive selected.
`GET /api/annas-archive/search?q=` returns the legacy camelCase result array.
Search is anonymous and keeps the legacy French-first order. The browser
submits row numbers against an opaque, short-lived server snapshot. Neither
provider credentials nor download links are in the browser forms. As with other
Inkpipe routes, an external link shows an inert page and cross-origin
submissions are refused.

`POST /api/annas-archive/download` accepts the legacy
`{items,subfolder?,newFolder?}` JSON shape and returns `{started}` on acceptance.
The service accepts 1–16 items per batch, with three waiting batches and one
worker that processes one book at a time. A full queue returns HTTP 503.
Acceptance means every book has a Jobs record committed in one transaction. An
accepted browser review token is consumed once. A full queue or a failed
registration leaves it available for retry. On shutdown the worker is cancelled
and joined. One transaction marks active and waiting jobs interrupted before
the job lock is released. If SQLite stays busy for 250 ms, the next startup
retries recovery. During a download, an update blocked by another writer
retries in 250 ms intervals for up to five seconds, checking for cancellation
between attempts. Search consumes existing discovery lane places. The browser
folder lookup uses the existing Copyparty lane.

The configured mirror is tried first, then up to two distinct fallback origins.
Each anonymous HTML search has a 2 MiB response limit and shows at most 250
results. Fast-link JSON is limited to 16 KiB, with up to 8 seconds per mirror
for either operation. A recognized invalid-key or no-membership reply ends
mirror attempts. The API key goes through curl’s stdin. Result text redacts raw and
URL-encoded copies of the saved key, and cover URLs with credentials are
removed. A direct download URL containing the saved key is refused. The
download URL may name another HTTP(S) origin. HTTPS
mirrors require HTTPS file URLs. The file request allows up to 1 GiB and 120 seconds. It accepts a direct HTTP
200 response and follows no redirects. A URL that redirects, even to a valid file,
therefore fails where the Bun implementation could continue.

The worker derives a safe filename from the book title, then uses a recognized
metadata extension, a recognized URL extension, or `.bin`. Download progress
with a known length and upload progress appear in Jobs. The job proceeds from
download to Copyparty upload when configured, as books are already in their
delivery format. Without Copyparty, the download can finish and its private
temporary file is cleaned up, as in the Bun implementation. Files are also
removed after failures or cancellations. If Copyparty may have stored a file,
Jobs shows the shared delivery warning to check Copyparty before retrying.

## Verify with fixtures

Run `BLOOD_NO_VERDICT_CACHE=1 blood --frozen test -k archive` from `blood/`.
The loopback fixtures exercise failover, the API and browser forms, partial
download progress, one upload per file, terminal failures, and shutdown.
For a manual browser replay, save a synthetic mirror and Copyparty URL in a
disposable settings directory, choose Anna’s Archive in Search, pick two
results and an existing folder, and submit. Both jobs should reach Done and
both fixture files should arrive in the chosen folder.
