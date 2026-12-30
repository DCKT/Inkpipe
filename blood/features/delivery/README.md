# Delivery

Copyparty folders, the upload of a finished file, and the private directories jobs
work in. D5 and D6 use all three.

## API

The legacy shapes, under `/api/copyparty/folders`.

| Request           | Success                                    |
| ----------------- | ------------------------------------------ |
| `GET`             | `200 {"folders": [...]}`                   |
| `POST {"name"}`   | `200 {"name"}`, the value as sent          |
| `DELETE {"name"}` | `200 {"name"}`, the value as sent          |

| Failure                          | Status | `_tag`                    |
| -------------------------------- | ------ | ------------------------- |
| No address, on POST and DELETE   | 503    | `CopypartyNotConfigured`  |
| Copyparty failed or refused      | 502    | `CopypartyHttpError`      |
| Too many requests at once        | 503    | `CopypartyHttpError`      |
| A name that is not sent upstream | 502    | `CopypartyFolderError`    |
| Not a JSON object with a name    | 400    | `RequestValidationError`  |
| Settings unreadable              | storage status | `ConfigLoadError` |

Without an address the list is empty, as legacy answered. A foreign `Host` or
`Origin` gets 403, another content type 415. The routes run outside the
application lock in the `delivery` lane: 2 at once, none waiting. A client that
leaves cancels the request to Copyparty.

## Folders

`folders` holds names as Copyparty writes them: percent-encoded, without the
trailing slash. Both entry shapes are read (`["name/"]` and `{"href": "name/"}`)
and a directory key query is dropped. A listed name stands for the bytes it
decodes to, which need not be UTF-8 (a Shift-JIS folder, say). Those bytes are
compared and sent back as they are, never as display text. `DELETE` reads its name
as a listed one and `POST` takes its name as typed. `Folder.requested` applies the
same split to `subfolder` and `newFolder`. A new folder's name must be UTF-8.

Nested names (`a/b`) are allowed, as in legacy. Each part is checked: no empty
part, `.`, `..` or control character, at most 255 bytes, 8 parts and 512 bytes in
all. A backslash is refused in text names. In other names it is often half a
Shift-JIS character, so it is refused only where it would leave a `.` or `..`
beside it. Every part is percent-encoded.

A part equal to `.uqe` is refused, however a listed name encodes it. With `--uqe`,
or `--og` which turns it on, Copyparty looks for `/.uqe/` in the request as
written, case and all, and reads what follows as base64 of a query for the folder
above, `?delete` included. A part that only contains `.uqe`, or `.UQE`, does not
match.

`DELETE` removes the folder and all in it, as legacy did, but:

- the upload folder itself cannot be named;
- the parent is listed first and only a listed folder is deleted, because the same
  request would delete a file;
- a listing decides a deletion only when it has `dirs` and `files` once each, as
  arrays, and `perms` with `read`;
- the parent is listed again, because Copyparty answers 200 even when it could not
  delete everything. If that look fails, the server log says so.

Copyparty's own delete already needs read access.

## Password

It goes in Copyparty's `PW` request header, not the legacy `pw=` query parameter,
so it stays out of Copyparty's and any proxy's access log. curl receives it on
stdin. It is never in an error or a log line.

A server could reflect it in a name. Listed names containing it are left out, and
it is removed from a reported file name or path, only when it has 12 characters or
more and was not part of what was asked for. A shorter one is likely to be an
ordinary word, and hiding every folder or file that shares it would hide what is
really there while telling a reader nothing. The accepted cost: a password under
12 characters that a server did reflect in a name would be shown.

Checked against Copyparty's
[devnotes](https://github.com/9001/copyparty/blob/hovudstraum/docs/devnotes.md#http-api)
and `copyparty/httpcli.py`: the password is read from `?pw=`, then the `PW`
header, before any request is dispatched, so the header serves listing, mkdir,
scan, delete and PUT. A server started with another `--pw-hdr`, or with it
disabled, treats Inkpipe as anonymous.

## Creating, for jobs

`create_folder` returns `Created` only when Copyparty answers `201`; an existing
folder answers `405` and is `Existed`. **That answer is the authority on whether a
folder is new.** D5 must call it for every folder it means to create and treat
`Existed` as existing, whatever the picker or a request's `newFolder` claimed.

`Created` carries a `CreatedFolder`, the only thing `discard_folder` takes, so a
job cannot delete a folder it did not make. It is linear: it cannot be copied, and
must be used up once, by `discard_folder` or, after a delivery, by
`CreatedFolder.keep`. It remembers the address and password it was made with, so a
settings change cannot point the deletion elsewhere. `discard_folder` deletes
only on a complete listing with no entry at all, counted before anything is left
out. Anything else keeps the folder.

It sends `?delete&lim=1` and then looks at the parent. From reading `handle_rm`
and `_handle_rm` in Copyparty's source, **not tried on a real Copyparty**: `lim`
counts files over the whole tree, hidden ones included, so `lim=1` deletes one at
most; the empty folders inside and then the folder itself are removed; one that
still holds something stays, with a `200`. An empty folder is removed. `lim=0`, or
none, means no limit. A server that ignores `lim` deletes everything.

Races that remain: Copyparty checks and then creates, so two clients making the
same name at the same moment can both be told they made it. What Copyparty leaves
out of a listing cannot be seen: names starting with a dot without the `dot`
permission, which include another client's unfinished upload, and broken links.
With `lim=1`, such a file, or one put there between the look and the deletion, can
cost that one file, not the rest.

## Upload

`upload_file(config, folder, path, name, limits, progress)` streams a regular file
with `PUT` and succeeds only when Copyparty confirms every byte. Copyparty normally renames rather than overwrite, so `Uploaded.name` and
`Uploaded.renamed` report the name it chose. On a volume with the `daw` flag, a
password that may delete overwrites instead. Missing folders are created.
Defaults: 1 hour in all, 2 minutes without progress.

**D5 and D6 must match the result.** `InFolder` is the requested folder.
`Elsewhere` is a file stored whole that Copyparty reports in another place, or
none (`path` is then empty): the `rotf` and `rotn` volume flags file by date,
`--up-site` with a path adds it to the address, and a folder that already has the
file's name takes the upload inside itself. It is delivered: never send it again.
Show the user the path.

`MayBeStored` means the file, or part of it, may be on Copyparty: the connection
failed after it opened, the reply was a `5xx`, or a success came without a usable
size. Do not retry it automatically. It is not removed: its name there is unknown
and the requested name may belong to another file. `Failed` means a refusal,
nothing sent, or a confirmed size that is wrong.

## Job directories

`open_job_dir(data_dir, job)` makes `<data>/jobs-tmp/job-<id>` (mode 0700). Hold
it with `defer { let _ = dir.remove() }`, which also runs on failure and
cancellation. `main` calls `sweep_job_dirs` at startup. Both do nothing unless this
server owns the jobs of the data directory, so another server's files are safe. A
server that becomes the owner while running sweeps at its next start. A directory
that cannot be removed is logged and the sweep goes on.

## For D5 and D6

- Run the work as a job: the request starts it and returns. The lanes have no
  room for long requests.
- A server killed with `kill -9` leaves curl running for up to the upload's whole
  limit. Do not retry an interrupted upload automatically.
- The client has no call that downloads to a file; D5 needs one.
- `Listing.readable` says whether the upload folder could be read. When it is
  false, give the picker no list (`folders: .None`), so that it claims nothing
  about what is new.

## Limits

Listing, creating and deleting: 10 s. A listing: 8 MiB, 300,000 JSON values, depth
64 and 5,000 folders.

## Folder picker

`inkpipe.web.shell.folder_picker` renders a list of existing folders and a new
name, which wins when given. Without scripts it submits `folder` and `new-folder`;
`chosen_folder` reads them by the legacy `folderSelect` rules, comparing bytes. A
name that is not text, or that two folders share once shown, is followed by the
form Copyparty listed. It composes accented Latin and Cyrillic letters, voiced
kana and Korean syllables, not all of Unicode NFC, so an "is new" claim can be
wrong. `create_folder` settles it.

No page shows it until D5.
