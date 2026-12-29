use anyhow::{bail, Result};
use clap::Parser;
use indicatif::{MultiProgress, ProgressBar, ProgressDrawTarget, ProgressStyle};
use kcc_core::{profile, Options};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Manga → Kobo converter. Input: folder, .cbz or .cbr. Output: .epub (default) or .cbz
#[derive(Clone, Copy, clap::ValueEnum)]
enum Format {
    /// Kobo-native fixed-layout EPUB (.kepub.epub)
    Kepub,
    /// Plain EPUB (.epub)
    Epub,
    Cbz,
}

#[derive(Parser)]
#[command(version)]
struct Cli {
    /// Input files or folders
    inputs: Vec<PathBuf>,
    /// Device profile id (see --list-profiles)
    #[arg(short, long, default_value = "kobo-libra-colour")]
    profile: String,
    /// Output directory (default: current directory)
    #[arg(short, long)]
    output: Option<PathBuf>,
    /// Keep double-page spreads whole
    #[arg(long)]
    no_split: bool,
    /// Disable margin auto-crop
    #[arg(long)]
    no_crop: bool,
    /// Disable rainbow artifact filtering
    #[arg(long)]
    no_erase_rainbow: bool,
    #[arg(long, default_value_t = 85)]
    quality: u8,
    /// Output format
    #[arg(short, long, value_enum, default_value_t = Format::Kepub)]
    format: Format,
    /// Book title (default: input name)
    #[arg(long)]
    title: Option<String>,
    #[arg(long)]
    author: Option<String>,
    /// dc:language
    #[arg(long, default_value = "ja")]
    lang: String,
    /// Books converted at the same time (pages inside each book are always parallel too).
    /// Each running book keeps its pages in memory, so raise this with care.
    #[arg(short, long, default_value_t = 2)]
    jobs: usize,
    /// Worker threads for page processing, shared by all books (default: all cores)
    #[arg(long)]
    threads: Option<usize>,
    /// Machine-readable output: one JSON object per book on stdout (progress and warnings go to stderr)
    #[arg(long)]
    json: bool,
    #[arg(long)]
    list_profiles: bool,

    // KCC-compatible flags, so a wrapper written for KCC keeps working. Hidden from --help.
    /// (KCC compat, no-op) manga reading order is always on
    #[arg(long, hide = true)]
    manga_style: bool,
    /// (KCC compat, no-op) pages are always fitted to the screen
    #[arg(long, hide = true)]
    upscale: bool,
    /// (KCC compat, no-op) colour profiles always keep colour
    #[arg(long, hide = true)]
    forcecolor: bool,
    /// (KCC compat, no-op) the rainbow eraser is on by default
    #[arg(long, hide = true)]
    eraserainbow: bool,
    /// (KCC compat) same as --format epub
    #[arg(long, hide = true)]
    nokepub: bool,
    /// (KCC compat) 0 = no crop, 1 or 2 = crop
    #[arg(long, hide = true)]
    cropping: Option<u8>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    if cli.list_profiles {
        for p in profile::PROFILES {
            println!("{:<18} {}x{} {}  {}", p.id, p.width, p.height, if p.color { "color" } else { "gray " }, p.name);
        }
        return Ok(());
    }
    if cli.inputs.is_empty() {
        bail!("no input given");
    }
    if let Some(n) = cli.threads {
        rayon::ThreadPoolBuilder::new().num_threads(n.max(1)).build_global()?;
    }
    let prof = profile::find(&cli.profile)?;
    let format = if cli.nokepub && matches!(cli.format, Format::Kepub) { Format::Epub } else { cli.format };
    let opts = Options { split_spreads: !cli.no_split, crop: !cli.no_crop && cli.cropping != Some(0), erase_rainbow: !cli.no_erase_rainbow, jpeg_quality: cli.quality, title: cli.title.clone(), author: cli.author.clone(), lang: cli.lang.clone() };
    // One title for many books would be wrong; only honour --title for a single input.
    let opts = if cli.inputs.len() > 1 {
        if opts.title.is_some() {
            eprintln!("warning: --title ignored with several inputs (each book uses its file name)");
        }
        Options { title: None, ..opts }
    } else {
        opts
    };
    let dir = cli.output.clone().unwrap_or_else(|| PathBuf::from("."));
    std::fs::create_dir_all(&dir)?;
    let ext = match format { Format::Kepub => "kepub.epub", Format::Epub => "epub", Format::Cbz => "cbz" };
    let style = ProgressStyle::with_template("{spinner} {msg} {pos} pages").unwrap();
    let multi = if cli.json { MultiProgress::with_draw_target(ProgressDrawTarget::stderr()) } else { MultiProgress::new() };
    let failures = AtomicUsize::new(0);

    // Book-level workers are plain threads, NOT a rayon pool: a rayon pool would also run each
    // book's page-level par_iter, capping total CPU at `jobs` threads. Pages use the global pool.
    // Decide every output path up front: two inputs must never share one (they run concurrently).
    let mut taken = std::collections::HashSet::new();
    let outputs: Vec<PathBuf> = cli
        .inputs
        .iter()
        .map(|input| {
            // file_stem would cut a folder named "Vol.1" to "Vol".
            let base = if input.is_dir() { input.file_name() } else { input.file_stem() }
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "out".into());
            let mut name = format!("{base}.kobo.{ext}");
            let mut n = 2;
            while !taken.insert(name.clone()) {
                name = format!("{base}-{n}.kobo.{ext}");
                n += 1;
            }
            dir.join(name)
        })
        .collect();
    let next = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..cli.jobs.max(1).min(cli.inputs.len()) {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(input) = cli.inputs.get(i) else { break };
                let out = outputs[i].clone();
                let label = out.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                let pb = multi.add(ProgressBar::new_spinner().with_style(style.clone()).with_message(label));
                pb.enable_steady_tick(std::time::Duration::from_millis(120));
                let result = kcc_core::convert(input, &out, prof, &opts, || pb.inc(1));
                pb.finish_and_clear();
                match result {
                    Ok(r) => {
                        if cli.json {
                            let skipped: Vec<_> = r.failed.iter().map(|(n, e)| serde_json::json!({"page": n, "error": e})).collect();
                            println!("{}", serde_json::json!({
                                "input": input, "output": out, "ok": true,
                                "pages_in": r.pages_in, "pages_out": r.pages_out, "skipped": skipped,
                            }));
                        } else {
                            let mut msg = format!("{} → {} ({} in, {} out)", input.display(), out.display(), r.pages_in, r.pages_out);
                            for (n, e) in &r.failed {
                                msg.push_str(&format!("\n  skipped {n}: {e}"));
                            }
                            let _ = multi.println(msg);
                        }
                    }
                    Err(e) => {
                        if cli.json {
                            println!("{}", serde_json::json!({"input": input, "output": out, "ok": false, "error": e.to_string()}));
                        } else {
                            let _ = multi.println(format!("FAILED {}: {e}", input.display()));
                        }
                        failures.fetch_add(1, Ordering::Relaxed);
                    }
                }
            });
        }
    });
    if failures.load(Ordering::Relaxed) > 0 {
        std::process::exit(1);
    }
    Ok(())
}
