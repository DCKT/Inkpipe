pub mod crop;
pub mod epub;
pub mod error;
pub mod process;
pub mod profile;
pub mod rainbow;
mod resize;
pub mod source;

use error::{Error, Result};
use rayon::prelude::*;
use std::io::Write;
use std::path::Path;

pub use process::Options;
pub use profile::Profile;

#[derive(Debug, Default)]
pub struct Report {
    pub pages_in: usize,
    pub pages_out: usize,
    /// (page name, error message) for pages skipped.
    pub failed: Vec<(String, String)>,
}

/// Convert one input (dir/cbz/cbr) into a CBZ. `on_page` is called after each page.
pub fn convert(
    input: &Path,
    output: &Path,
    profile: &Profile,
    opts: &Options,
    on_page: impl Fn() + Sync,
) -> Result<Report> {
    let raw = source::load(input)?;
    let mut report = Report { pages_in: raw.len(), ..Default::default() };

    let book_crop = plan_book_crop(&raw, opts);

    // Never split the first page: a wraparound cover would make the back cover page 1.
    let no_split = Options { split_spreads: false, ..opts.clone() };
    let results: Vec<_> = raw
        .into_par_iter()
        .enumerate()
        .map(|(i, p)| {
            let r = process::process_page(&p.data, profile, if i == 0 { &no_split } else { opts }, book_crop.as_ref());
            on_page();
            (p.name, r)
        })
        .collect();

    let mut pages = Vec::new();
    for (name, r) in results {
        match r {
            Ok(mut p) => pages.append(&mut p),
            Err(e) => report.failed.push((name, e.to_string())),
        }
    }
    if pages.is_empty() {
        return Err(Error::NoPages);
    }
    report.pages_out = pages.len();

    // Write to a temp file and rename, so a crash never leaves a half-written book.
    let tmp = output.with_extension("part");
    let is_epub = output.extension().is_some_and(|e| e.eq_ignore_ascii_case("epub"));
    let written = if is_epub {
        let title = opts
            .title
            .clone()
            .or_else(|| input.file_stem().map(|s| s.to_string_lossy().into_owned()))
            .unwrap_or_else(|| "Untitled".into());
        epub::write(&tmp, &pages, &epub::Meta { title, author: opts.author.clone(), lang: opts.lang.clone(), width: profile.width, height: profile.height })
    } else {
        write_cbz(&tmp, &pages)
    };
    if let Err(e) = written {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    std::fs::rename(&tmp, output)?;
    Ok(report)
}

/// Measure up to ~24 evenly spaced pages and derive one crop for the whole book.
fn plan_book_crop(raw: &[source::RawPage], opts: &Options) -> Option<crop::BookCrop> {
    // The cover is excluded, and a crop needs at least three measurements.
    if !opts.crop || raw.len() < 4 {
        return None;
    }
    let step = (raw.len() / 24).max(1);
    let sample: Vec<&source::RawPage> = raw.iter().skip(1).step_by(step).collect();
    let measures: Vec<crop::PageMeasure> = sample
        .par_iter()
        .filter_map(|p| {
            let img = image::load_from_memory(&p.data).ok()?;
            let (w, h) = image::GenericImageView::dimensions(&img);
            if process::is_spread(w, h) {
                return None;
            }
            Some(crop::PageMeasure { size: (w, h), content: crop::content_bbox(&img)? })
        })
        .collect();
    crop::plan(&measures)
}

fn write_cbz(path: &Path, pages: &[process::OutPage]) -> Result<()> {
    let mut zw = zip::ZipWriter::new(std::io::BufWriter::new(std::fs::File::create(path)?));
    let zopts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (i, p) in pages.iter().enumerate() {
        zw.start_file(format!("{:05}.{}", i + 1, p.ext), zopts)?;
        zw.write_all(&p.data)?;
    }
    zw.finish()?;
    Ok(())
}
