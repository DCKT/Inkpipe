import { describe, it, expect } from "@effect/vitest"
import type { AppConfig } from "@inkpipe/shared"
import {
  buildKccArgs,
  buildKccRustArgs,
  resolveRustBinary,
  rustFailureMessage,
  rustUnsupportedInput,
  rustUnsupportedReason,
} from "./Kcc"

function makeDefaultKccConfig(overrides: Partial<AppConfig["kcc"]> = {}): AppConfig["kcc"] {
  return {
    dockerImage: "ghcr.io/ciromattia/kcc:latest",
    profile: "KoBO",
    format: "Auto",
    mangaStyle: false,
    webtoon: false,
    twoPanel: false,
    upscale: true,
    stretch: false,
    hq: false,
    gamma: 1.0,
    cropping: "1",
    croppingPower: 1.0,
    forceColor: true,
    forcePng: false,
    noAutoContrast: false,
    blackBorders: false,
    whiteBorders: false,
    splitter: "0",
    noProcessing: false,
    eraseRainbow: true,
    coverFill: false,
    batchSplit: "0",
    targetSize: 0,
    customWidth: 0,
    customHeight: 0,
    noKepub: false,
    engine: "kcc",
    rustBinaryPath: "bin/kcc-rust",
    ...overrides,
  }
}

function makeConfig(kccOverrides: Partial<AppConfig["kcc"]> = {}): AppConfig {
  return {
    prowlarr: { url: "", apiKey: "" },
    alldebrid: { apiKey: "" },
    kcc: makeDefaultKccConfig(kccOverrides),
    copyparty: { url: "", uploadPath: "/", password: "" },
    komga: { url: "", apiKey: "", defaultLibraryId: "" },
    annasArchive: { apiKey: "", baseUrl: "https://annas-archive.org" },
    telegram: { botToken: "", chatId: "" },
    general: { publicUrl: "" },
  }
}

describe("buildKccArgs", () => {
  it("always includes profile, cropping, title, author", () => {
    const args = buildKccArgs("comic.cbz", makeConfig())

    expect(args).toContain("--profile")
    expect(args).toContain("KoBO")
    expect(args).toContain("--cropping")
    expect(args).toContain("1")
    expect(args).toContain("--title")
    expect(args).toContain("comic")
    expect(args).toContain("--author")
    expect(args).toContain("")
  })

  it("parses filename for title (removes extension)", () => {
    const args = buildKccArgs("Naruto_T01.cbz", makeConfig())

    const titleIdx = args.indexOf("--title")
    expect(args[titleIdx + 1]).toBe("Naruto_T01")
  })

  describe("boolean flags", () => {
    it("includes --upscale when enabled (default)", () => {
      const args = buildKccArgs("comic.cbz", makeConfig())
      expect(args).toContain("--upscale")
    })

    it("excludes --upscale when disabled", () => {
      const args = buildKccArgs("comic.cbz", makeConfig({ upscale: false }))
      expect(args).not.toContain("--upscale")
    })

    it("includes --forcecolor when enabled (default)", () => {
      const args = buildKccArgs("comic.cbz", makeConfig())
      expect(args).toContain("--forcecolor")
    })

    it("excludes --forcecolor when disabled", () => {
      const args = buildKccArgs("comic.cbz", makeConfig({ forceColor: false }))
      expect(args).not.toContain("--forcecolor")
    })

    it("includes --eraserainbow when enabled (default)", () => {
      const args = buildKccArgs("comic.cbz", makeConfig())
      expect(args).toContain("--eraserainbow")
    })

    it("excludes --eraserainbow when disabled", () => {
      const args = buildKccArgs("comic.cbz", makeConfig({ eraseRainbow: false }))
      expect(args).not.toContain("--eraserainbow")
    })

    it("excludes all disabled boolean flags", () => {
      const args = buildKccArgs(
        "comic.cbz",
        makeConfig({
          upscale: false,
          forceColor: false,
          eraseRainbow: false,
        }),
      )
      expect(args).not.toContain("--upscale")
      expect(args).not.toContain("--forcecolor")
      expect(args).not.toContain("--eraserainbow")
    })

    it("includes --manga-style when enabled", () => {
      const args = buildKccArgs("manga.cbz", makeConfig({ mangaStyle: true }))
      expect(args).toContain("--manga-style")
    })

    it("includes --webtoon when enabled", () => {
      const args = buildKccArgs("webtoon.cbz", makeConfig({ webtoon: true }))
      expect(args).toContain("--webtoon")
    })

    it("includes --stretch when enabled", () => {
      const args = buildKccArgs("comic.cbz", makeConfig({ stretch: true }))
      expect(args).toContain("--stretch")
    })

    it("includes --hq when enabled", () => {
      const args = buildKccArgs("comic.cbz", makeConfig({ hq: true }))
      expect(args).toContain("--hq")
    })

    it("includes --nokepub when enabled", () => {
      const args = buildKccArgs("comic.cbz", makeConfig({ noKepub: true }))
      expect(args).toContain("--nokepub")
    })
  })

  describe("conditional value flags", () => {
    it("includes --format when not Auto", () => {
      const args = buildKccArgs("comic.cbz", makeConfig({ format: "MOBI" }))
      expect(args).toContain("--format")
      expect(args).toContain("MOBI")
    })

    it("excludes --format when Auto (default)", () => {
      const args = buildKccArgs("comic.cbz", makeConfig())
      expect(args).not.toContain("--format")
    })

    it("includes --gamma when not 1.0", () => {
      const args = buildKccArgs("comic.cbz", makeConfig({ gamma: 1.5 }))
      expect(args).toContain("--gamma")
      expect(args).toContain("1.5")
    })

    it("excludes --gamma when 1.0 (default)", () => {
      const args = buildKccArgs("comic.cbz", makeConfig())
      expect(args).not.toContain("--gamma")
    })

    it("includes --croppingpower when not 1.0", () => {
      const args = buildKccArgs("comic.cbz", makeConfig({ croppingPower: 0.8 }))
      expect(args).toContain("--croppingpower")
      expect(args).toContain("0.8")
    })

    it("includes --splitter when not 0", () => {
      const args = buildKccArgs("comic.cbz", makeConfig({ splitter: "1" }))
      expect(args).toContain("--splitter")
      expect(args).toContain("1")
    })

    it("includes --batchsplit when not 0", () => {
      const args = buildKccArgs("comic.cbz", makeConfig({ batchSplit: "1" }))
      expect(args).toContain("--batchsplit")
      expect(args).toContain("1")
    })

    it("includes --targetsize when > 0", () => {
      const args = buildKccArgs("comic.cbz", makeConfig({ targetSize: 100 }))
      expect(args).toContain("--targetsize")
      expect(args).toContain("100")
    })

    it("includes --customwidth when > 0", () => {
      const args = buildKccArgs("comic.cbz", makeConfig({ customWidth: 1920 }))
      expect(args).toContain("--customwidth")
      expect(args).toContain("1920")
    })

    it("includes --customheight when > 0", () => {
      const args = buildKccArgs("comic.cbz", makeConfig({ customHeight: 1080 }))
      expect(args).toContain("--customheight")
      expect(args).toContain("1080")
    })

    it("excludes zero-value numeric flags", () => {
      const args = buildKccArgs("comic.cbz", makeConfig())
      expect(args).not.toContain("--targetsize")
      expect(args).not.toContain("--customwidth")
      expect(args).not.toContain("--customheight")
    })
  })

  describe("all flags disabled + non-default values", () => {
    it("returns minimal args when everything is off", () => {
      const args = buildKccArgs(
        "book.cbz",
        makeConfig({
          format: "EPUB",
          gamma: 1.5,
          croppingPower: 0.9,
          splitter: "2",
          batchSplit: "1",
          targetSize: 50,
          customWidth: 1000,
          customHeight: 1500,
          upscale: false,
          forceColor: false,
          eraseRainbow: false,
          mangaStyle: true,
          noKepub: true,
        }),
      )

      // Always present
      expect(args).toContain("--profile")
      expect(args).toContain("--cropping")
      expect(args).toContain("--title")
      expect(args).toContain("--author")
      // Enabled boolean
      expect(args).toContain("--manga-style")
      expect(args).toContain("--nokepub")
      // Disabled boolean
      expect(args).not.toContain("--upscale")
      expect(args).not.toContain("--forcecolor")
      expect(args).not.toContain("--eraserainbow")
      // Conditional
      expect(args).toContain("--format")
      expect(args).toContain("EPUB")
      expect(args).toContain("--gamma")
      expect(args).toContain("1.5")
      expect(args).toContain("--croppingpower")
      expect(args).toContain("0.9")
    })
  })
})

describe("buildKccRustArgs", () => {
  const args = (overrides: Partial<AppConfig["kcc"]> = {}) =>
    buildKccRustArgs("/tmp/inkpipe/job/My Manga v01.cbz", "/tmp/inkpipe/job", makeConfig(overrides))

  it("reads the input in place, writes to the job dir and asks for JSON", () => {
    const a = args()
    expect(a).toContain("--json")
    expect(a.at(-1)).toBe("/tmp/inkpipe/job/My Manga v01.cbz")
    expect(a[a.indexOf("--output") + 1]).toBe("/tmp/inkpipe/job")
    expect(a[a.indexOf("--title") + 1]).toBe("My Manga v01")
    expect(a[a.indexOf("--profile") + 1]).toBe("KoBO")
    expect(a[a.indexOf("--cropping") + 1]).toBe("1")
  })

  it("converts one book at a time (inkpipe queues conversions itself)", () => {
    const a = args()
    expect(a[a.indexOf("--jobs") + 1]).toBe("1")
  })

  it("keeps KCC-only options out of the command line", () => {
    const a = args({ mangaStyle: true, upscale: true, forceColor: true, gamma: 1.5, hq: true })
    for (const flag of [
      "--manga-style",
      "--upscale",
      "--forcecolor",
      "--gamma",
      "--hq",
      "--author",
    ]) {
      expect(a).not.toContain(flag)
    }
  })

  it("disables the rainbow eraser only when asked to", () => {
    expect(args({ eraseRainbow: true })).not.toContain("--no-erase-rainbow")
    expect(args({ eraseRainbow: false })).toContain("--no-erase-rainbow")
  })

  it("writes KEPUB by default, plain EPUB with noKepub, CBZ when requested", () => {
    expect(args()).not.toContain("--format")
    expect(args({ noKepub: true }).join(" ")).toContain("--format epub")
    expect(args({ format: "CBZ" }).join(" ")).toContain("--format cbz")
    expect(args({ format: "CBZ", noKepub: true }).join(" ")).not.toContain("--format epub")
  })
})

describe("rustUnsupportedReason", () => {
  it("accepts the formats kcc-rust can write", () => {
    for (const format of ["Auto", "EPUB", "CBZ"] as const) {
      expect(rustUnsupportedReason(makeConfig({ format, profile: "KoLC" }))).toBeUndefined()
    }
  })

  it("rejects the formats it cannot write, naming the format", () => {
    for (const format of ["MOBI", "KFX", "PDF"] as const) {
      expect(rustUnsupportedReason(makeConfig({ format, profile: "KoLC" }))).toContain(format)
    }
  })
})

describe("rustUnsupportedReason profile check", () => {
  it("accepts KCC Kobo ids in any case, and kobo-* ids", () => {
    for (const profile of ["KoLC", "kolc", "KoL", "KoAH2O", "kobo-libra-colour"]) {
      expect(rustUnsupportedReason(makeConfig({ profile }))).toBeUndefined()
    }
  })

  it("rejects inkpipe's KoBO default and non-Kobo profiles, naming the profile", () => {
    for (const profile of ["KoBO", "K11", "KPW5", ""]) {
      expect(rustUnsupportedReason(makeConfig({ profile }))).toContain(`"${profile}"`)
    }
  })
})

describe("rustUnsupportedInput", () => {
  it("rejects PDFs only", () => {
    expect(rustUnsupportedInput("/tmp/a/Book.PDF")).toContain("PDF")
    expect(rustUnsupportedInput("/tmp/a/Book.cbz")).toBeUndefined()
    expect(rustUnsupportedInput("/tmp/a/Book.cbr")).toBeUndefined()
  })
})

describe("resolveRustBinary", () => {
  it("keeps absolute paths and bare command names", () => {
    expect(resolveRustBinary("/opt/kcc-rust")).toBe("/opt/kcc-rust")
    expect(resolveRustBinary("kcc-rust")).toBe("kcc-rust")
  })

  it("resolves a relative path from the repo root, not the process cwd", () => {
    const resolved = resolveRustBinary("bin/kcc-rust")
    expect(resolved.endsWith("/bin/kcc-rust")).toBe(true)
    expect(resolved).not.toBe("bin/kcc-rust")
    expect(resolved.endsWith("/packages/server/bin/kcc-rust")).toBe(false)
  })
})

describe("rustFailureMessage", () => {
  const failure = '{"input":"a.cbz","ok":false,"error":"zip: invalid Zip archive"}'

  it("returns the JSON error even when stderr has progress output", () => {
    expect(rustFailureMessage(`${failure}\n`, "warning: something")).toBe(
      "zip: invalid Zip archive",
    )
  })

  it("ignores successful books and non-JSON lines", () => {
    const ok = '{"input":"b.cbz","ok":true,"pages_in":3,"pages_out":3,"skipped":[]}'
    expect(rustFailureMessage(`noise\n${ok}\n${failure}`, "")).toBe("zip: invalid Zip archive")
  })

  it("falls back to stderr, then stdout", () => {
    expect(rustFailureMessage("", "boom\n")).toBe("boom")
    expect(rustFailureMessage("plain output", "")).toBe("plain output")
  })
})
