# Library

Browses the saved Komga: libraries, series, books and covers. Pages are at
`/komga`, labelled Library.

## Routes

| Route                                | Result                                                                  |
| ------------------------------------ | ----------------------------------------------------------------------- |
| `GET /api/komga/libraries`           | Bare array of `{id, name}`.                                             |
| `POST /api/komga/series`             | Optional string `libraryId`. All series, every provider page.           |
| `GET /api/komga/thumbnail?seriesId=` | `{"thumbnail": "data:image/jpeg;base64,…"}`.                            |
| `POST /api/komga/books`              | String `seriesId`. All books, highest number first.                     |
| `GET /komga?library=&filter=&page=`  | Series covers. No `library` means the saved default, an empty one all.  |
| `GET /komga/series?series=`          | One series with its books, 100 a page (`bp`).                           |
| `GET /komga/cover?series=`           | The thumbnail as a picture, cached privately for an hour.               |

The library, filter and pages live in the address, so Back and bookmarks work.
The filter is a GET form over titles and needs no script.

| Failure                                | Answer                                                          |
| -------------------------------------- | --------------------------------------------------------------- |
| No URL or API key saved                | API 503 `KomgaNotConfigured`. Pages 303 to `/settings?komgaNotConfigured=true`. |
| Komga status, timeout, redirect, reply | 502 `KomgaHttpError`, or a page with a retry link.              |
| Too many requests already running      | 503 in the route's form.                                        |
| Unknown series                         | Page 404.                                                       |
| Unknown or deleted library             | Page 404 with a link to all series.                             |
| Cross-origin or non-loopback `Host`    | 403. A link from another site gets a page that asks Komga nothing. |

A cover that is missing answers 404, one that is not a JPEG, PNG or WebP 502.
The page draws a blank book underneath each picture.

## Books beyond 500

The legacy app read page 0 with 500 books and hid the rest. Compatibility left
this unresolved. **Decision: read every page**, with the legacy sort
(`metadata.numberSort,desc`) so that pages join in order, within the bounds
below. Books seen twice are kept once.

## Bounds

| Limit                          | Value                                |
| ------------------------------ | ------------------------------------ |
| One provider request           | 30 s, 16 MiB, 300,000 JSON values    |
| One listing                    | 60 s, 40 pages of 500, 20,000 items, 64 MiB |
| Libraries                      | 500                                  |
| Cover                          | 8 s, 5 MiB                           |
| Series drawn on a page         | 60                                   |
| Books drawn on a page          | 100                                  |
| Pages and listings at once     | 1 running, 1 waiting up to 5 s       |
| Covers and thumbnails at once  | 3 running, 15 waiting up to 10 s     |

A listing is marked partial when Komga's page count grows (it is then read on to
the new end), a page brings nothing new, fewer items arrive than announced, or a
count is not a whole number that fits the listing. An empty first page that
describes an empty listing is complete.

Each page can use only the bytes left in the listing budget. A first page over
the byte limit returns an error. If a later page exceeds the remaining budget,
or the listing runs out of time after its first page, Inkpipe keeps the pages it
already read. Partial API responses send `X-Inkpipe-Truncated: true`, and the
browser page explains the limit.

A thumbnail that runs its whole 8 s is not asked for again for 5 minutes (256
such covers are remembered). Four different ones in a row, with no answer in
between, refuse all covers for 10 s without asking. Three can be at Komga at once,
so three slow covers, or one pause of Komga, cost only themselves. Once covers time
out, new probes wait if the pending ones could reach four. A provider response
reopens admission, and a waiting client can leave without starting a provider
request. The wait is bounded by the cover timeout.

One bad cover costs one cover. A silent Komga is asked four times, never more than
three at once, and is given up on after about 16 s: the three first probes time
out, then the fourth. A cover that has waited 8 s for the fourth is answered "Too
many library requests" just before that, as is one that has waited 10 s for a place. Each probe has its own start time and 8 s
provider timeout. Browsers share connections between tabs, so a tab can also wait for
another tab's cover requests to finish.

A browser holds up to six connections to one host, across its tabs, so it asks
for at most six covers at once. A reader who leaves a page leaves those six in
the lane until the server notices, a few milliseconds for a waiting one and
about 50 ms for a running one, while the next page's six arrive at once. The
cover lane has 18 places: the page shown and two left behind. A request that
finds them all taken gets a 503 with `Retry-After`, and `<img>` does not ask
again, so its picture stays blank until the page is loaded again. That takes
more than one browser's worth of requests.

Komga's lanes hold 20 of the 31 unlocked handlers. A third library page asked
for at once can be refused.

## Ids and secrets

Ids are percent-encoded into one path segment. One that is empty, `.`, `..`,
longer than 255 bytes or holds `/`, `\` or a control character is never put in
an address. The API key reaches curl on stdin and is replaced by `…` in every
provider field. Provider error bodies are not shown.

## For other features

[`Catalog.series()`](service.blood) returns every series with its name and
metadata title as `inkpipe.domain.SeriesName`, ready for `find_best_match`. The
caller runs it outside the application lock, from a route it claims itself.

## Differences from the legacy app

- Redirects are failures, not followed, so the key stays on the configured host.
- Items without a string id fail the reply. Missing strings are empty and
  unreadable counts zero.
- A thumbnail must be an image. The API keeps the `image/jpeg` label.
- A series opens on its own page instead of a dialog.
- The API routes require a loopback `Host` and same origin and send no CORS
  headers, as settings do.
