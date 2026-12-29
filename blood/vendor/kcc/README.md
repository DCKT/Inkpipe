# kcc-rust

A fast, manga-only converter for Kobo e-readers, written in Rust. A Rust alternative to
[Kindle Comic Converter](https://github.com/ciromattia/kcc) (KCC) with a CLI only.

It reads a folder of images, a `.cbz`/`.zip`, or a `.cbr`/`.rar`, and writes a fixed-layout,
right-to-left book for Kobo (`.kepub.epub` by default). A bad page is skipped and reported
instead of aborting the whole book.

## Build

```sh
cargo build --release          # binary: target/release/kcc
cargo test
```

## Usage

```sh
kcc [OPTIONS] <INPUT>...
```

```sh
# One volume, defaults (Kobo Libra Colour, .kepub.epub, written to the current directory)
kcc "Volume 01.cbz"

# Several volumes, two books at a time, into ./out
kcc Vol*.cbz -o out -j 2

# Another device, plain EPUB, French metadata
kcc "Volume 01.cbr" -p kobo-clara -f epub --lang fr --title "Volume 01" --author "Author"

# List device profiles
kcc --list-profiles
```

Output is named `<input name>.kobo.<ext>` (`-2`, `-3`... is added if two inputs would get the same name) (`.kepub.epub`, `.epub` or `.cbz`).
Existing files with the same name are overwritten. Output is written to a temporary
`.part` file first and renamed when complete, so a crash never leaves a half-written book.

## Options

| Option | Default | Description |
|---|---|---|
| `<INPUT>...` | required | Folders, `.cbz`/`.zip` or `.cbr`/`.rar` files. Several allowed. |
| `-p, --profile <ID>` | `kobo-libra-colour` | Target device. See `--list-profiles`. |
| `-o, --output <DIR>` | current directory | Output directory (created if missing). |
| `-f, --format <FMT>` | `kepub` | `kepub` = `.kepub.epub` (Kobo-native renderer), `epub` = plain `.epub`, `cbz` = images only. |
| `-j, --jobs <N>` | `2` | **Books converted at the same time.** See [Parallelism](#parallelism). |
| `--threads <N>` | all cores | **Worker threads shared by page processing.** Caps total CPU use. |
| `--title <TEXT>` | input file name | Book title. Ignored when several inputs are given. |
| `--author <TEXT>` | none | Book author. |
| `--lang <CODE>` | `ja` | `dc:language` of the book. |
| `--quality <N>` | `85` | JPEG quality, 1-100. |
| `--no-split` | off | Keep double-page spreads whole instead of splitting them. |
| `--no-crop` | off | Disable the margin crop. |
| `--no-erase-rainbow` | off | Disable the rainbow-artifact filter. |
| `--json` | off | One JSON object per book on stdout (see below); progress and warnings go to stderr. |
| `--list-profiles` | | Print the device profiles and exit. |

Exit status is `1` if any input failed, `0` otherwise. Pages skipped inside a book that
otherwise converted are listed under the book's result line but do not change the exit status.

## Machine-readable output (`--json`)

One line per book, printed when that book finishes (so the order follows completion, not the command line):

```json
{"input":"Vol 01.cbz","output":"out/Vol 01.kobo.kepub.epub","ok":true,"pages_in":194,"pages_out":194,"skipped":[]}
{"input":"bad.cbz","output":"out/bad.kobo.kepub.epub","ok":false,"error":"zip: invalid Zip archive: Could not find EOCD"}
```

`skipped` lists pages dropped from an otherwise successful book as `{"page": "...", "error": "..."}`.
The exit status is `1` if any book has `"ok": false`.

**KCC-compatible flags.** For wrappers written for KCC, these are accepted (hidden from `--help`):
`--manga-style`, `--upscale`, `--forcecolor` and `--eraserainbow` are no-ops (that behaviour is already the
default), `--nokepub` means `--format epub`, and `--cropping 0` disables the crop. KCC's own Kobo profile ids are accepted as `--profile` values, case-insensitively (`KoLC` = `kobo-libra-colour`,
`KoL`, `KoC`, `KoCC`, `KoS`, `KoF`, `KoE`, `KoAO`, ...). Anything else, including `KoBO`, is an error.

## Parallelism

Two independent levels, both configurable:

- **Pages inside a book** are always processed in parallel on a shared thread pool, using
  all cores by default. Limit it with `--threads N` (for example to keep the machine
  responsive).
- **Books** are converted `--jobs N` at a time (default 2). Extra books wait for a free slot.

ZIP decompression shares the page worker pool. Each worker releases its input page after
processing it. The book keeps the encoded pages until it writes the output archive.
A higher `--jobs` setting can overlap output with image processing and increases the
number of books held in memory.

Keep `--jobs` low for large archives: every running book holds its encoded pages in memory.

Measured on an M1 Pro (10 cores, machine under load), converting a 194-page JPEG CBZ to the default
Kobo Libra Colour KEPUB, median of five warm runs: **3.5 s and 430 MiB peak memory** with this
version, against 5.4 s and 911 MiB before the ZIP streaming and resizer rewrite (about 1.5x faster,
53% less memory). On an idle machine it is faster still (one run measured 2.3 s).

## What the converter does to each page

1. Natural-sorts pages (`2.jpg` before `10.jpg`) and ignores non-image files and `__MACOSX`.
2. Splits double-page spreads (width more than 1.1x height) into two pages, **right half first**
   (manga reading order). The first page is never split, so a wraparound cover stays one cover.
3. Crops margins with **one crop for the whole book**: ~24 pages are measured, and the crop is the
   largest one that keeps the content of 90% of them (so a full-bleed page can't disable it). A page
   whose content sticks out of the crop keeps its own content, nothing is clipped. Crops that would
   remove less than 3% of the page are skipped. This keeps the art the same size from page to page.
4. Fits the page to the screen (Lanczos3, enlarging small pages) and centres it on a canvas of exactly
   the screen size, filled with the page's own background colour, so every page has the same size.
   Grayscale profiles convert to grayscale; colour profiles keep colour.
5. Removes rainbow artifacts on colour e-ink screens: a 2-D FFT notch filter on brightness
   only, a port of KCC's `--eraserainbow` (damps diagonal frequencies by 90%).
6. Encodes as JPEG.

The EPUB is fixed-layout, `page-progression-direction="rtl"`, with the first page as cover and
the device resolution as the viewport of every page.

## Device profiles

| ID | Resolution | Colour |
|---|---|---|
| `kobo-clara` | 1072x1448 | no |
| `kobo-libra` | 1264x1680 | no |
| `kobo-libra-colour` | 1264x1680 | yes |
| `kobo-clara-colour` | 1072x1448 | yes |
| `kobo-sage` | 1440x1920 | no |
| `kobo-elipsa` | 1404x1872 | no |
| `kobo-aura-one` | 1404x1872 | no |
| `kobo-mini-touch` 600x800, `kobo-glo` 768x1024, `kobo-glo-hd` 1072x1448, `kobo-aura` 758x1024, `kobo-aura-hd` 1080x1440, `kobo-aura-h2o` 1080x1430, `kobo-nia` 758x1024 | | no |

## Differences from KCC

- Manga only: right-to-left order is always on, there are no webtoon or two-panel modes.
- Kobo only, CLI only, no Docker or external binaries (CBR is read with the bundled `unrar` library).
- No gamma, auto-contrast, palette quantization, `--hq` or `--stretch` options yet.

## Layout

```
crates/kcc-core   library: sources, page processing, rainbow filter, EPUB/CBZ writers
crates/kcc-cli    the `kcc` binary
```

## License

MIT OR Apache-2.0
