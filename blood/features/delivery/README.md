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
and a directory key query is dropped. The legacy web app decodes each name with
`safeDecode`, so `DELETE` decodes its name the same way, and `POST` takes its name
as typed. `Folder.requested` applies the same split to `subfolder` and `newFolder`.

Nested names (`a/b`) are allowed, as in legacy. Each part is checked: no empty
part, `.`, `..`, control character or backslash, at most 255 bytes, 8 parts and
512 bytes in all. Every part is percent-encoded. A `Folder` holds only checked
parts below the configured upload path.

`DELETE` removes the folder and all in it, as legacy did, but:

- the upload folder itself cannot be named;
- the parent is listed first and only a listed folder is deleted, because the same
  request would delete a file;
- the parent is listed again, because Copyparty answers 200 even when it could not
  delete everything.

So deleting needs read access as well as delete access. Legacy did not.

## Password

It goes in Copyparty's `PW` request header, not the legacy `pw=` query parameter,
so it stays out of Copyparty's and any proxy's access log. curl receives it on
stdin. It is never in an error, and listed names containing it are left out.

Checked against Copyparty's
[devnotes](https://github.com/9001/copyparty/blob/hovudstraum/docs/devnotes.md#http-api)
and `copyparty/httpcli.py`: the password is read from `?pw=`, then the `PW`
header, before any request is dispatched, so the header serves listing, mkdir,
scan, delete and PUT. A server started with another `--pw-hdr`, or with it
disabled, treats Inkpipe as anonymous.

## Creating, for jobs

`create_folder` returns `Created` only when Copyparty says it made the folder; an
existing one answers `405` and is `Existed`. `Created` carries a `CreatedFolder`,
the only thing `discard_folder` accepts, so a job cannot delete a folder it did not
make. `discard_folder` keeps a folder that holds anything or cannot be listed.

Races that remain: Copyparty checks and then creates, so two clients making the
same name at the same moment can both be told they made it. A file put into the
folder between `discard_folder`'s look and its deletion is deleted with it. Hidden
files are seen only if the password may see them.

## Upload

`upload_file(config, folder, path, name, limits, progress)` streams a regular file
with `PUT` and succeeds only when Copyparty confirms every byte. Copyparty renames
rather than overwrite, so `Uploaded.name` and `Uploaded.renamed` report the name it
chose. Missing folders are created. Defaults: 1 hour in all, 2 minutes without
progress.

A failed or cancelled upload can leave an incomplete file on Copyparty, which the
error says. It is not removed: its name there is unknown and the requested name may
belong to another file.

## Job directories

`open_job_dir(data_dir, job)` makes `<data>/jobs-tmp/job-<id>` (mode 0700). Hold
it with `defer { let _ = dir.remove() }`, which also runs on failure and
cancellation. `main` calls `sweep_job_dirs` at startup. Both do nothing unless this
server owns the jobs of the data directory, so another server's files are safe. A
server that becomes the owner while running sweeps at its next start.

## Limits

Listing, creating and deleting: 10 s. A listing: 8 MiB, 300,000 JSON values, depth
64 and 5,000 folders.

## Folder picker

`inkpipe.web.shell.folder_picker` renders a list of existing folders and a new
name, which wins when given. Without scripts it submits `folder` and `new-folder`;
`chosen_folder` reads them by the legacy `folderSelect` rules. It composes accented
Latin letters and voiced kana, not all of Unicode NFC. No page shows it until D5.
