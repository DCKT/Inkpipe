import { Context, Effect, Layer } from "effect"
import { spawn } from "node:child_process"
import { basename, isAbsolute, parse, relative, resolve } from "node:path"
import { fileURLToPath } from "node:url"
import type { AppConfig, KccConfig } from "@inkpipe/shared"
import { KccError } from "@inkpipe/shared"
import { ConfigService } from "../core/Config"
import { FileManagerService } from "../pipeline/FileManager"
import { LogService } from "../core/Log"

export class KccService extends Context.Service<
  KccService,
  {
    readonly convert: (
      inputPath: string,
      outputDir: string,
      overrides?: Partial<KccConfig>,
      onLog?: (line: string) => void,
    ) => Effect.Effect<string, KccError>
  }
>()("KccService") {}

const KCC_CONTAINER_NAME = "inkpipe-kcc"
const KCC_DATA_DIR = "/data"

export function buildKccArgs(inputFilename: string, config: AppConfig): string[] {
  const kcc = config.kcc
  const args: string[] = [
    "--profile",
    kcc.profile,
    "--cropping",
    kcc.cropping,
    "--title",
    parse(inputFilename).name,
    "--author",
    "",
  ]

  const booleanFlags: [boolean, string][] = [
    [kcc.mangaStyle, "--manga-style"],
    [kcc.webtoon, "--webtoon"],
    [kcc.twoPanel, "--two-panel"],
    [kcc.upscale, "--upscale"],
    [kcc.stretch, "--stretch"],
    [kcc.hq, "--hq"],
    [kcc.forceColor, "--forcecolor"],
    [kcc.forcePng, "--forcepng"],
    [kcc.noAutoContrast, "--noautocontrast"],
    [kcc.blackBorders, "--blackborders"],
    [kcc.whiteBorders, "--whiteborders"],
    [kcc.noProcessing, "--noprocessing"],
    [kcc.eraseRainbow, "--eraserainbow"],
    [kcc.coverFill, "--coverfill"],
    [kcc.noKepub, "--nokepub"],
  ]
  for (const [enabled, flag] of booleanFlags) {
    if (enabled) args.push(flag)
  }

  if (kcc.format !== "Auto") args.push("--format", kcc.format)
  if (kcc.gamma !== 1.0) args.push("--gamma", String(kcc.gamma))
  if (kcc.croppingPower !== 1.0) args.push("--croppingpower", String(kcc.croppingPower))
  if (kcc.splitter !== "0") args.push("--splitter", kcc.splitter)
  if (kcc.batchSplit !== "0") args.push("--batchsplit", kcc.batchSplit)
  if (kcc.targetSize > 0) args.push("--targetsize", String(kcc.targetSize))
  if (kcc.customWidth > 0) args.push("--customwidth", String(kcc.customWidth))
  if (kcc.customHeight > 0) args.push("--customheight", String(kcc.customHeight))

  return args
}

/** KCC output formats the kcc-rust binary can produce. */
const RUST_FORMATS: Partial<Record<KccConfig["format"], readonly string[]>> = {
  Auto: [],
  EPUB: [],
  CBZ: ["--format", "cbz"],
}

/** KCC's Kobo profile ids, which kcc-rust accepts (case-insensitively) next to its own `kobo-*` ids. */
const RUST_KCC_PROFILES = [
  "KoMT",
  "KoG",
  "KoGHD",
  "KoA",
  "KoAHD",
  "KoAH2O",
  "KoAO",
  "KoN",
  "KoC",
  "KoCC",
  "KoL",
  "KoLC",
  "KoF",
  "KoS",
  "KoE",
] as const

const isRustProfile = (profile: string): boolean =>
  profile.toLowerCase().startsWith("kobo-") ||
  RUST_KCC_PROFILES.some((id) => id.toLowerCase() === profile.toLowerCase())

/** The reason kcc-rust can't honour this config, if any (Kobo profiles; EPUB/KEPUB or CBZ output). */
export function rustUnsupportedReason(config: AppConfig): string | undefined {
  if (RUST_FORMATS[config.kcc.format] === undefined) {
    return `kcc-rust cannot produce ${config.kcc.format}; use Auto, EPUB or CBZ, or switch the engine back to kcc`
  }
  if (!isRustProfile(config.kcc.profile)) {
    return `kcc-rust does not know the profile "${config.kcc.profile}"; use a Kobo profile such as KoLC (Libra Colour) or KoL`
  }
  return undefined
}

/** kcc-rust reads folders, CBZ/ZIP and CBR/RAR; PDFs still need KCC. */
export function rustUnsupportedInput(inputPath: string): string | undefined {
  return inputPath.toLowerCase().endsWith(".pdf")
    ? "kcc-rust cannot read PDF files; switch the engine back to kcc for this file"
    : undefined
}

const REPO_ROOT = fileURLToPath(new URL("../../../../../", import.meta.url))

/** Relative binary paths resolve from the repo root (/app in Docker), never from the process cwd. */
export function resolveRustBinary(path: string): string {
  return isAbsolute(path) || !path.includes("/") ? path : resolve(REPO_ROOT, path)
}

/** With `--json`, kcc-rust reports a failed book as a JSON line on stdout; stderr only has progress. */
export function rustFailureMessage(stdout: string, stderr: string): string {
  for (const line of stdout.split("\n")) {
    try {
      const parsed: unknown = JSON.parse(line)
      if (
        typeof parsed === "object" &&
        parsed !== null &&
        "ok" in parsed &&
        parsed.ok === false &&
        "error" in parsed &&
        typeof parsed.error === "string"
      ) {
        return parsed.error
      }
    } catch {
      // not a JSON line
    }
  }
  return stderr.trim() || stdout.trim()
}

/**
 * Arguments for the kcc-rust binary. It reads the input in place and writes next to `outputDir`
 * (no Docker volume juggling). Options KCC has and kcc-rust lacks are ignored on purpose; they
 * default to what inkpipe's defaults already do (manga order, upscale, colour, spread split).
 */
export function buildKccRustArgs(
  inputPath: string,
  outputDir: string,
  config: AppConfig,
): string[] {
  const kcc = config.kcc
  const args: string[] = [
    "--json",
    "--jobs",
    "1",
    "--profile",
    kcc.profile,
    "--cropping",
    kcc.cropping,
    "--title",
    parse(inputPath).name,
    "--output",
    outputDir,
  ]
  if (!kcc.eraseRainbow) args.push("--no-erase-rainbow")
  // Plain EPUB when KEPUB is disabled; an explicit CBZ format wins over that.
  const formatArgs = RUST_FORMATS[kcc.format] ?? []
  if (formatArgs.length > 0) args.push(...formatArgs)
  else if (kcc.noKepub) args.push("--format", "epub")
  args.push(inputPath)
  return args
}

let kccQueue: Promise<void> = Promise.resolve()

function enqueueKcc(fn: () => Promise<string>): Promise<string> {
  return new Promise<string>((resolve, reject) => {
    kccQueue = kccQueue
      .catch(() => {})
      .then(() => fn())
      .then(resolve, reject)
  })
}

export const KccServiceLive = Layer.effect(
  KccService,
  Effect.gen(function* () {
    const configService = yield* ConfigService
    const fileManager = yield* FileManagerService
    const log = yield* LogService

    const convert = (
      inputPath: string,
      outputDir: string,
      overrides?: Partial<KccConfig>,
      onLog?: (line: string) => void,
    ) =>
      Effect.gen(function* () {
        const config = yield* configService.loadConfig.pipe(
          Effect.mapError((e) => new KccError({ message: e.message })),
        )
        const effectiveConfig: AppConfig = overrides
          ? { ...config, kcc: { ...config.kcc, ...overrides } }
          : config
        const inputFilename = basename(inputPath)
        const useRust = effectiveConfig.kcc.engine === "kcc-rust"
        const unsupported = useRust
          ? (rustUnsupportedReason(effectiveConfig) ?? rustUnsupportedInput(inputPath))
          : undefined
        if (unsupported) return yield* new KccError({ message: unsupported })
        const kccArgs = useRust ? [] : buildKccArgs(inputFilename, effectiveConfig)
        const isDocker = yield* fileManager.isRunningInDocker
        const context = yield* Effect.context<never>()

        return yield* Effect.tryPromise({
          try: () =>
            enqueueKcc(
              () =>
                new Promise<string>((resolve, reject) => {
                  let command = "docker"
                  let args: string[]
                  if (useRust) {
                    // The saved path, never the per-conversion override: a request must not choose what to execute.
                    command = resolveRustBinary(config.kcc.rustBinaryPath)
                    args = buildKccRustArgs(inputPath, outputDir, effectiveConfig)
                  } else if (isDocker) {
                    const tempBase = "/tmp/inkpipe"
                    const relPath = relative(tempBase, outputDir)
                    const containerInput = `${KCC_DATA_DIR}/${relPath}/${inputFilename}`
                    const containerOutput = `${KCC_DATA_DIR}/${relPath}`
                    args = [
                      "exec",
                      KCC_CONTAINER_NAME,
                      "c2e",
                      ...kccArgs,
                      containerInput,
                      "-o",
                      containerOutput,
                    ]
                  } else {
                    args = [
                      "run",
                      "--rm",
                      "-v",
                      `${outputDir}:/data`,
                      config.kcc.dockerImage,
                      ...kccArgs,
                      `/data/${inputFilename}`,
                      "-o",
                      "/data",
                    ]
                  }

                  Effect.runSyncWith(context)(
                    log.info("kcc", `Starting conversion: ${inputFilename}`),
                  )
                  Effect.runSyncWith(context)(
                    log.info(
                      "kcc",
                      `Engine ${useRust ? "kcc-rust" : "kcc"}: ${command} ${args.join(" ")}`,
                    ),
                  )

                  const proc = spawn(command, args)

                  let stdout = ""
                  let stderr = ""

                  proc.stdout.on("data", (data: Buffer) => {
                    stdout += data.toString()
                    const line = data.toString().trim()
                    Effect.runSyncWith(context)(log.info("kcc", `stdout: ${line}`))
                    onLog?.(line)
                  })

                  proc.stderr.on("data", (data: Buffer) => {
                    stderr += data.toString()
                    const line = data.toString().trim()
                    Effect.runSyncWith(context)(log.info("kcc", `stderr: ${line}`))
                    onLog?.(line)
                  })

                  proc.on("close", (code: number) => {
                    Effect.runSyncWith(context)(log.info("kcc", `Process exited with code ${code}`))
                    if (code === 0) {
                      Effect.runSyncWith(context)(
                        log.info("kcc", `Conversion succeeded for: ${inputFilename}`),
                      )
                      resolve(stdout)
                    } else {
                      Effect.runSyncWith(context)(
                        log.error("kcc", `Conversion failed for: ${inputFilename}`),
                      )
                      Effect.runSyncWith(context)(log.error("kcc", `stderr: ${stderr}`))
                      reject(
                        new Error(
                          `KCC exited with code ${code}: ${useRust ? rustFailureMessage(stdout, stderr) : stderr}`,
                        ),
                      )
                    }
                  })

                  proc.on("error", (err: Error) => {
                    Effect.runSyncWith(context)(
                      log.error("kcc", `Failed to start KCC: ${err.message}`),
                    )
                    reject(
                      new Error(`Failed to start ${useRust ? "kcc-rust" : "KCC"}: ${err.message}`),
                    )
                  })
                }),
            ),
          catch: (e) => {
            const message = e instanceof Error ? e.message : String(e)
            return new KccError({ message })
          },
        })
      })

    return { convert }
  }),
)
