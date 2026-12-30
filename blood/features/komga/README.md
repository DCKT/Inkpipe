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
| Pages and listings at once     | 1 running, none waiting              |
| Covers and thumbnails at once  | 1 running, 6 waiting up to 10 s      |

A listing is marked partial when Komga's page count grows (it is then read on to
the new end), a page brings nothing new, fewer items arrive than announced, a
count is not a whole number that fits the listing, or the 60 s run out after the
first page. The API then sends `X-Inkpipe-Truncated: true` and the page says so.

A thumbnail that runs its whole 8 s is not asked for again for 5 minutes (256
such covers are remembered). Three different ones in a row, with no answer in
between, refuse all covers for 10 s without asking; any answer ends that. So one
bad cover costs one cover and a silent Komga does not hold the lane for one
timeout after another. With one cover running at a time, healthy covers queued
behind a silent one can still be refused once their 10 s wait is up. A browser
shares its connections between tabs, so while covers wait, another tab of the
same browser can be delayed by up to one cover timeout.

Komga's lanes hold eight of the fourteen unlocked handlers. The waiting line for
covers is as long as a browser has connections because a lane counts a waiting
request against it until that request takes up its place, up to 5 ms after the
place is free. If a lane counted free places too, three running and three
waiting covers would lose none, and pages could wait.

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
