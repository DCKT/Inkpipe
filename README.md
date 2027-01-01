<p align="center">
  <img src="packages/web/public/icon-512.png" width="96" alt="Inkpipe" />
</p>

# Inkpipe

Manga/comic pipeline: search, download, convert, and upload to your e-reader.

> **⚠️ Disclaimer:** This project is developed solely to reflect my personal usage and needs. It is not intended for general production use, and stability, backwards compatibility, and support are not guaranteed.

## Features

- **Search** Prowlarr for manga/comics
- **Download** via AllDebrid
- **Convert** CBZ/CBR/ZIP/RAR/PDF to EPUB using KCC (Kindle Comic Converter)
- **Upload** to Copyparty file server
- **Browse** your Komga library with covers and filters
- **Watch** for new releases and get notified via web push and/or Telegram

## Pipeline

Each job runs through the following stages (`packages/server/src/layers/pipeline/Pipeline.ts`):

```mermaid
flowchart TD
    A[Create job] --> B[UPLOADING\nUpload magnet/URL to AllDebrid]
    B --> C{Ready?}
    C -- no --> D[DEBRID_PROCESSING\nPoll AllDebrid every 3s]
    D --> C
    C -- yes --> E[DOWNLOADING\nUnlock + download files]
    E --> F{.epub already\npresent in job dir?}
    F -- yes --> H[Skip conversion]
    F -- no --> G{Comic files found?\n.cbz/.cbr/.zip/.rar/.pdf}
    G -- yes --> G1[Extract .cbr/.rar if needed]
    G1 --> G2[CONVERTING\nkcc.convert -> EPUB]
    G -- no --> H
    G2 --> H
    H --> I{Copyparty\nconfigured?}
    I -- no --> K[DONE]
    I -- yes --> J[UPLOADING_COPYPARTY\nupload .epub, else .cbz/.cbr,\nelse .zip/.rar/.pdf]
    J --> K[DONE]
    K --> L[Cleanup job dir + delete magnet]

    C -- error/status>=5 --> X[FAILED]
    X --> L
```

Notes:

- If an `.epub` file already exists in the job directory, KCC conversion is skipped entirely.
- Copyparty upload prefers `.epub`, then falls back to `.cbz`/`.cbr`, then `.zip`/`.rar`/`.pdf`, and is skipped if Copyparty isn't configured.
- On failure at any stage, the job is marked `FAILED` and cleanup (temp files + AllDebrid magnet) always runs.

## Architecture

The [Blood workspace](blood/README.md) includes a local development server,
an archive checker, SQLite migration tools and Rust KCC. Keep using the Bun
commands below to run Inkpipe.
The [migration plan](docs/blood-migration.md) covers the rebuild, Rust KCC integration and rollback.

Monorepo: five packages managed by Bun workspaces.

| Package            | Description                         | Stack                                            |
| ------------------ | ----------------------------------- | ------------------------------------------------ |
| `packages/shared`  | Domain types, API contracts, errors | Effect Schema v4                                 |
| `packages/db`      | SQLite database layer (WAL mode)    | Bun SQLite, Effect v4                            |
| `packages/server`  | HTTP API + pipeline orchestration   | Bun.serve, Effect v4, @effect/platform-bun       |
| `packages/watcher` | Background watch process            | Effect v4, web-push, Telegram Bot API            |
| `packages/web`     | Foldkit SPA frontend                | Foldkit (Effect), @foldkit/ui, Tailwind v4, Vite |

## Local development

```bash
# Install dependencies
bun install

# Start both server and frontend
bun run dev

# Server: http://localhost:3000
# Web:   http://localhost:5173

# Run tests
bun run test

# Type check all packages
bun run typecheck
```

## Docker

```bash
docker compose up -d
```

Access at `http://localhost:3001` (port mapped from container 3000).

Data (database, settings, push keys) is persisted in the `inkpipe-data` Docker volume. To back up or use a host directory instead:

```yaml
# In docker-compose.yml, replace the named volume with a bind mount:
volumes:
  - ~/.inkpipe:/data
```

### kcc-rust engine (experimental)

Settings → Converter → **Engine** switches conversions from the KCC container to
[kcc-rust](../kcc), a Rust converter for Kobo (manga, EPUB/KEPUB or CBZ). It runs as a plain binary inside
the inkpipe container, with no extra container. The prebuilt Linux binaries are committed in `bin/`
(`kcc-rust-linux-amd64`, `kcc-rust-linux-arm64`); the image copies the one matching its architecture to
`/app/bin/kcc-rust`, the default **kcc-rust binary path** (relative paths resolve from `/app`). The runtime image
installs `libstdc++6` for it. The kcc-rust commit each binary was built from is recorded in the commit message
that updated it.

To update the binaries, build them from the kcc-rust source for both platforms and replace the files in `bin/`:

```bash
docker buildx build --platform linux/arm64 -f <Dockerfile> --output type=local,dest=out-arm64 ../kcc
docker buildx build --platform linux/amd64 -f <Dockerfile> --output type=local,dest=out-amd64 ../kcc
```

When running locally (not in Docker), point the path at a `kcc` binary built with `cargo build --release`.

What differs from KCC: only Kobo profiles (KCC ids such as `KoLC` work), output is EPUB (KEPUB by default),
plain EPUB with "Disable Kepub", or CBZ, and no PDF input. Options kcc-rust does not have (gamma, HQ, stretch, ...)
are ignored. The engine can also be chosen per conversion on the Convert page.

## Configuration

Settings are persisted to `~/.inkpipe/inkpipe.db` (Bun SQLite). Set `INKPIPE_DATA_DIR` to override this path (Docker uses `/data` by default). Required:

- **Prowlarr** — URL + API key for torrent search
- **AllDebrid** — API key for debrid service
- **KCC** — Docker image for comic conversion
- **Copyparty** (optional) — URL for file uploads
- **Komga** (optional) — URL + API key for library browsing
- **Telegram** (optional) — bot token + chat ID for watch notifications

### Telegram notifications

Watches notify over web push by default; add a Telegram bot to also get alerts on your phone.

1. Message [@BotFather](https://t.me/BotFather) on Telegram, run `/newbot`, and copy the bot token it gives you.
2. Message [@userinfobot](https://t.me/userinfobot) (or your new bot itself) to get your numeric chat ID.
3. In Inkpipe, go to **Settings → Telegram**, paste the bot token and chat ID, save, then click **Send Test Message** to confirm it works.

The watcher process sends a Telegram message (alongside the existing push notification) whenever a watch finds new matches.
