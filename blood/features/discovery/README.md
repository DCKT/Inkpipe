# Discovery

Search and Latest against the saved Prowlarr. Title matching lives in
[domain](../../domain/titles.blood) so watches and Komga badges can share it.

## Routes

| Route                  | Result                                                                   |
| ---------------------- | ------------------------------------------------------------------------ |
| `GET /api/search?q=`   | Releases, newest first. An absent `q` searches for the empty string.     |
| `GET /api/latest`      | The same for categories 8010 and 7030.                                   |
| `GET /search`          | The search form. It asks Prowlarr nothing.                               |
| `GET /search?q=`       | Result page. The query is trimmed, and an empty one shows the form.      |
| `GET /latest`          | Latest page. Following its Refresh link asks again.                      |

| Failure                               | Status and `_tag`               |
| ------------------------------------- | ------------------------------- |
| No URL or API key saved               | 503, `ProwlarrNotConfigured`    |
| Prowlarr status, timeout, bad reply   | 502, `ProwlarrHttpError`        |
| 4 provider requests already running   | 503, `ProwlarrHttpError`        |
| Badly encoded query                   | 400, `RequestValidationError`   |
| Cross-origin or non-loopback `Host`   | 403, except a followed link     |

Pages answer with the same status, an explanation and a retry link. A request
waits at most 30 seconds for up to 16 MiB. A reply over 20,000 releases or
1,000,000 JSON values is refused before it is parsed, because the parsed tree is
the cost.

Peak memory of the whole server, measured on macOS arm64 with synthetic replies
and four requests at once: 120 MB for 16 MiB of empty objects, 632 MB for one
object of 999,990 members, and 1.13 GB for a `/latest` page of 20,000 releases
whose 16 MiB of titles are all `<`, which escaping turns into a 68 MB page. An
idle server peaks at 6 MB. Review measured 1,494 MB for four replies that were
each one 16 MiB title of `&`. Other shapes could cost more than those tried.

The four provider routes run outside the application lock, four at a time. A
client that leaves, or only closes its sending side, cancels its request, and
shutdown does too. Either kills the curl child and frees the slot.

A top-level link from another site to `/search` or `/latest` (loopback `Host`,
`Sec-Fetch-Mode: navigate`, `Sec-Fetch-Dest: document`) gets a 200 page with the
query filled in or a Refresh button. Prowlarr is not asked until the user acts,
and the jobs panel is left out.

The address comes only from saved settings. Private and loopback hosts are
allowed. The API key reaches curl on stdin. It appears in no argument,
environment, log or error, and pages redact it from provider text. Search and
Latest return a null link for detected credentials, including percent-encoded,
hex and Base64 forms. Clean links retain their original JSON fields.

## Pages

Each page is its own document, so a late answer to an abandoned search cannot
replace a newer one. Without a script the only loading indication is the
browser's own. Rows are deduplicated by `guid`. The server retains a torrent
address with a detected credential only for the configured Prowlarr origin.

D5 enables the native result controls on Search and Latest. The browser posts
an opaque list token plus row numbers. The server resolves those numbers
against the exact retained results and uses its own magnet or torrent URL.
See the [download flow](../download/README.md) for batch, save and folder
behavior. Search and Latest show [Komga matches](../results/README.md)
from the same retained list as the selection and job actions.

## Differences from the legacy app

- Redirects are reported as failures, not followed, so the key stays on the
  configured host. Status texts come from a fixed table.
- A non-string link is `null`, a fractional size or seeder count is cut to a
  whole number, and a list item that is not an object fails the whole reply.
- Dates sort by code point, not by locale collation. The two agree on the
  timestamps Prowlarr sends.
- Pages show the UTC date where the legacy list used the browser's locale. A
  timestamp without a zone is read as UTC.
- The final sigma rule in lowercasing approximates Unicode's `cased` and
  case-ignorable sets. Next to a capital sigma, characters such as ß, ﬁ, 𝔸,
  U+180E, U+0345 and some combining marks can give the other sigma than the
  legacy app did.
- The provider routes require a loopback `Host` and same origin and send no CORS
  headers, as settings do.
