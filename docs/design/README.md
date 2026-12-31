# Koguchi: a design direction for Inkpipe

Open [`prototype/index.html`](prototype/index.html). It is plain HTML and one stylesheet, with fictional data and no JavaScript. The Blood app now follows it; see [the shell](../../blood/web/shell/README.md).

## Concept

小口 (_koguchi_) is the fore-edge of a book, the side you open. Weekly manga magazines print one black ink on coloured stock and change the paper between stories, so readers can find their place from the edge. Inkpipe works the same way: each section has its own paper and one ink, and the sidebar is the magazine's coloured fore-edge. It sits on the left because Japanese books bind on the right. On a phone it becomes the bottom tabs.

Four moments carry the identity:

1. **The press.** While a book converts, raw halftone pages feed into an e-reader and show inside it as clean greys. Nothing comes out, because the converter reports nothing until it finishes.
2. **The drain.** When the book is ready, the colour leaves the whole page and it becomes e-ink, with one refresh flash.
3. **The Overview** is a manga page: slanted gutters, with focus lines around unread alerts.
4. **The page turn.** Changing section reveals the new page from the fore-edge, at the angle of the gutters.

## Principles

- **Two tokens per page.** Everything is `--paper` or `--ink`. Selection, primary actions and errors swap them.
- **Manga grammar has a job.** Halftone density shows seeders. A round balloon is a status, a jagged one is an error, a dashed box is a lost connection. Focus lines appear only when something is unread; at zero the panel should stay plain (not drawn in the prototype).
- **Filters are pipes.** Branches in parallel mean "any", pipes in series mean "all".
- **English is the label.** Kanji are decoration with `lang="ja" aria-hidden="true"`.
- **Never invent progress.** Queued and running show no percentage or page count.
- **Working screens stay quiet.** Search, Latest and Settings are dense ruled lists with no artwork.

**Theme.** Both editions, following the system setting: black on coloured paper by day, tinted ink on near-black by night. This would replace the dark-only choice in ADR 0005. That ADR removed light mode because it tripled every token; here each edition is one `light-dark()` pair per section.

## References

| Source                                                                                                                                                     | Taken                                          | Left out                                            |
| ---------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------- | --------------------------------------------------- |
| [ComiPress, coloured paper in manga magazines](https://www.comipress.com/article/2006/10/29/941)                                                           | One ink on tinted stock; paper marks the story | Muddy paper texture                                 |
| [W3C, Japanese text layout](https://www.w3.org/TR/jlreq/) and [Shinchosha, book terms](http://www.shinchosha.co.jp/tosho/book_making_knowledge/index.html) | Right binding, so the fore-edge is on the left | Vertical text for the interface                     |
| [Natsume on panels](https://www.japanesestudies.org.uk/ejcjs/vol21/iss2/holt_fukuda.html)                                                                  | Panel size sets pace and importance            | Right-to-left order for English text                |
| [Takekuma on shape metaphors](https://www.japanesestudies.org.uk/ejcjs/vol24/iss3/curtin.html)                                                             | Focus lines, jagged outlines, speed lines      | Sweat drops, anger marks                            |
| [Screentone](https://en.wikipedia.org/wiki/Screentone) and [CSS halftone](https://leanrada.com/notes/pure-css-halftone/)                                   | Dot density as a value                         | Blur and contrast filters; a small SVG mask does it |
| [Modos Glider](https://github.com/Modos-Labs/Glider)                                                                                                       | Grey levels, the clearing flash                | A whole interface in grey (study A)                 |
| [Clip Studio, manuscript paper](https://tips.clip-studio.com/en-us/articles/733)                                                                           | Trimmed margins in the press                   | Crop marks everywhere (study B)                     |
| [ANN on manga spines](https://www.animenewsnetwork.com/answerman/2018-12-07/.140527)                                                                       | Legible, uniform spines for a series           | Copying any publisher's spine                       |
| [Businessweek redesign](https://www.format.com/magazine/bloomberg-businessweek-redesign-alexander-shoukas-chris-nosenzo)                                   | Loud type that still serves the words          | Its layouts                                         |

Control-room display guidance (ISA-101) was seen in search results only; the pages refused access. It informed study C and the Settings index, which marks only missing settings.

## Rejected directions

- [**A, Waveform**](studies/a-waveform.html): the app behaves like an e-ink panel. True to the product, but grey everywhere removes the quickest way to tell sections apart. It survives as the drain.
- [**B, Genkō**](studies/b-genko.html): a manuscript board where blue pencil is pending and ink is final. Clear for jobs, but it says little on Search or Settings.
- [**C, Mimic panel**](studies/c-mimic.html): one pipe diagram for the whole app. Good for status, poor for browsing, and it needs sideways scrolling on a phone. It survives as the filter pipes.

## Tokens

| Section       | Day paper / ink     | Night paper / ink   | Ink contrast, day / night | Soft text, day / night |
| ------------- | ------------------- | ------------------- | ------------------------- | ---------------------- |
| Overview      | `#f2f3f0` `#161616` | `#121312` `#eceeea` | 16.3 / 16.0               | 10.1 / 9.8             |
| Search        | `#ffd23f` `#1c1304` | `#1f1702` `#ffd75a` | 12.7 / 12.8               | 8.5 / 8.1              |
| Latest        | `#ff9db5` `#3d0418` | `#2e0512` `#ffabc0` | 8.7 / 10.3                | 6.1 / 6.6              |
| Convert       | `#ff7a4d` `#2b0700` | `#2a0a02` `#ff936c` | 7.2 / 8.4                 | 5.4 / 5.5              |
| Convert, done | `#e6e8e4` `#17181a` | `#101110` `#e2e4e0` | 14.4 / 14.8               | 9.1 / 9.1              |
| Library       | `#8fdcab` `#04291a` | `#052117` `#97e3b3` | 9.7 / 11.3                | 6.3 / 7.3              |
| Watches       | `#92cdfb` `#071f4d` | `#081a3d` `#a3d5fc` | 9.4 / 11.0                | 6.2 / 7.2              |
| Settings      | `#cfd2ce` `#161816` | `#1b1d1b` `#d3d5d2` | 11.7 / 11.5               | 7.8 / 7.4              |

- **Derived colour:** soft text is 80% ink. Fields are a lighter paper by day and a darker one by night.
- **Type:** Dela Gothic One for headings and numerals, Archivo (variable width and weight) for everything else. Book titles in Japanese use the system's Japanese font.
- **Spacing:** 2 px rules, square corners, 44 px minimum targets, 16 rem fore-edge from 64 rem wide.
- **Motion:** 140 ms for feedback, 260 ms for the page turn, 0.9 s for the drain. Controls work throughout.

## Component rules

- **Page:** `data-stock` on `body` picks the paper. No other colour is set by hand.
- **Buttons:** one filled button per task; the others are outlined. Row actions are underlined text.
- **Selection:** the row reverses and the bottom bar counts it, in CSS only.
- **Live conversion:** the press stays in the page. Only the fragment inside `.verdict` is replaced; its `data-state` drives the press and the paper through `:has()`.
- **Drop zone:** a native file input fills the box, so dropping a file needs no script.
- **Artwork** never receives clicks (`pointer-events: none`).
- **Dialogs:** `popover`, with errors shown inside.

## Checks

All in headless Chrome on macOS.

- **Contrast:** lowest measured text pair is 5.4:1; main ink is at least 7:1 on every paper.
- **Layout:** no horizontal overflow on any prototype page at 320, 390, 768, 1024, 1440 and 1920 px.
- **Targets:** none under 44 px at 390 px.
- **Keyboard:** on six main pages at two widths, Tab reached every control and each showed a focus outline.
- **Live updates:** with the repo's own htmx and SSE files under a strict content policy, queued, running, done and failed swapped correctly. The press kept its place across a repeated update.
- **Reduced motion:** no page turn, flash or sliding. Press pages change in steps every two seconds, and the colour still fades.
- **Forced colours:** Search and the running conversion were viewed and stay readable.
- **Weight:** at most 145.6 KB per page before compression (stylesheet 45.3, fonts 88.9, HTML up to 11.4), about 103 KB with gzip.

**Not checked:** Safari, Firefox, real phones, a Kobo browser, screen readers, or the kanji with a Japanese reader. 没, 落丁, 休載, 完, 刷 and 待 most need that reader. The press also loops with no pause control. Reviewers may accept it as a loading indicator under WCAG 2.2.2, but that is a judgement.

| Feature                                                                 | Chrome / Safari / Firefox | Without it                                               |
| ----------------------------------------------------------------------- | ------------------------- | -------------------------------------------------------- |
| [`light-dark()`](https://caniuse.com/mdn-css_types_color_light-dark)    | 123 / 17.5 / 120          | Section colours fail; this sets the minimum browser      |
| [`@property`](https://caniuse.com/mdn-css_at-rules_property)            | 85 / 16.4 / 128           | The drain is instant                                     |
| [`:has()`](https://caniuse.com/css-has)                                 | 105 / 15.4 / 121          | No press motion or drain; the status text still updates  |
| [Popover](https://caniuse.com/mdn-html_global_attributes_popover)       | 114 / 17 / 125            | The panels show inline                                   |
| [Page transitions](https://caniuse.com/cross-document-view-transitions) | 126 / 18.2 / 162          | Ordinary navigation; also the case when opened from disk |

The fallbacks come from the CSS rules and were not tested in old browsers.

## Assets and licences

| File                  | Bytes  | Source and licence                                                                     |
| --------------------- | ------ | -------------------------------------------------------------------------------------- |
| `fonts/archivo.woff2` | 72,112 | [Archivo](https://github.com/Omnibus-Type/Archivo) 2.001, Latin subset, OFL 1.1        |
| `fonts/dela.woff2`    | 12,112 | [Dela Gothic One](https://github.com/syakuzen/DelaGothic) 1.005, Latin subset, OFL 1.1 |
| `fonts/kanji.woff2`   | 4,632  | Same font, 26 interface characters only                                                |

Licence texts sit beside the fonts. All pages, covers and patterns are original SVG and CSS. All titles are invented.

## Port plan

Sizes are relative: S is one file, M is several files with tests, L crosses features.

| Step                               | Files                                                                                    | Size | Risk                                                                                                                                                                                                                       |
| ---------------------------------- | ---------------------------------------------------------------------------------------- | ---- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1. Serve the stylesheet and fonts  | `blood/app/server/assets.blood`; policy in `blood/web/shell/shell.blood`                 | M    | The policy needs `style-src 'self'`, `font-src 'self'` and `img-src 'self'` (plus `data:` if the dot mask stays inline). Assets need `INKPIPE_ASSET_DIR`; without it pages would be unstyled, so embed them or require it. |
| 2. Shell, fore-edge, Overview, 404 | `view.blood`, `shell_tests.blood`                                                        | M    | Tests assert on current markup. Overview panels need data from later steps; show only real ones.                                                                                                                           |
| 3. Settings                        | `settings_view.blood`, `form_parts.blood`, `settings_form.blood`, `settings_tests.blood` | M    | Keep secret handling and error text unchanged.                                                                                                                                                                             |
| 4. Convert                         | `convert_view.blood`, `converter_controls.blood`, `convert_tests.blood`                  | M    | Queued and running do not know the filename. The no-script page reloads every 2 s and would restart the press; use the still version there.                                                                                |
| 5. Jobs panel                      | D1's view                                                                                | M    | Land after D1.                                                                                                                                                                                                             |
| 6. Search and Latest               | D2's views, then D7                                                                      | L    | Land after D2. Sort and "select all" are server round trips.                                                                                                                                                               |
| 7. Library                         | D4's views                                                                               | L    | Spines need page counts. Covers come from Komga and add to page weight.                                                                                                                                                    |
| 8. Watches                         | E1's views                                                                               | L    | Editing filter groups without script needs a round trip per change.                                                                                                                                                        |

Steps 1 to 4 can ship first; later features then start in the new style.

## Decisions for the owner

1. Day and night, or night only as in ADR 0005?
2. Keep the kanji? They need a Japanese reader's check first.
3. Is the loud heading face right for daily use?
4. Allow the content policy and asset changes in step 1?
5. Should a series have its own page instead of a dialog?
