# Search and Latest results

Search and Latest show an **In Komga** label with the metadata title and book
count beside a matching Prowlarr release. An empty or oversized metadata title
falls back to the series name, or to an ellipsis if neither field fits. Labels
are capped at 512 UTF-8 bytes after redaction. Both series names and metadata
titles can win the match. The existing
title cleanup, UTF-16 trigrams and Jaccard score apply. A score of 0.4 qualifies.
Ties use the first series in catalog order.

The browser list keeps the labels with the same server-held snapshot as its
row numbers, checked states and download targets. Select all, Clear and form
errors reuse that snapshot. Each browser navigation has its own response.
The existing Jobs panel streams updates on both pages when the pinned htmx
assets are available.

Discovery reads one Komga catalog for a fresh nonempty browser listing, using
the same saved settings snapshot as Prowlarr. The work runs in the existing
four-request discovery lane outside the application lock. The Komga catalog
allows 3 seconds per request, 5 seconds for pagination, 2 MiB per reply, 8 MiB
across replies and 50,000 JSON values per reply. A failed Komga request leaves
the discovery rows usable. A catalog that reaches a limit can still provide
matches from the pages it read.

Matching indexes at most one million distinct title-trigram postings. It
spends at most two million posting visits per listing and at most 512 bytes
per title for the first 512 release rows. When the work budget runs out, the
unfinished row and subsequent rows appear without a label. The snapshot retains the display name and count for each match. The page
escapes the name before rendering.
The JSON discovery endpoints still serve the release array.

The loopback acceptance tests are in
[`app/server/results_tests.blood`](../../app/server/results_tests.blood).
For a browser check, configure synthetic Prowlarr and Komga providers, search
for a release whose filename matches a series name, then open Latest for one
that matches a metadata title. Use Select all, clear the selection, and start
a batch. With the pinned browser assets, open either results page in another
tab and watch the Jobs panel as the batch is accepted.
