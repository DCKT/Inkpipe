use crate::error::{Error, Result};
use rayon::prelude::*;
use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::Mutex;

pub struct RawPage {
    pub name: String,
    pub data: Vec<u8>,
}

fn is_image(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    let base = n.rsplit('/').next().unwrap_or(&n);
    !base.starts_with('.')
        && !n.starts_with("__macosx")
        && [".jpg", ".jpeg", ".png", ".webp", ".gif", ".bmp", ".tif", ".tiff"]
            .iter()
            .any(|e| n.ends_with(e))
}

/// Load every image from a directory, CBZ/ZIP or CBR/RAR, naturally sorted.
pub fn load(path: &Path) -> Result<Vec<RawPage>> {
    let mut pages = if path.is_dir() {
        load_dir(path)?
    } else {
        // Content wins over the extension: CBR files named .cbz (and vice versa) are common.
        let by_extension =
            match path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).as_deref() {
                Some("cbz") | Some("zip") => Some(Format::Zip),
                Some("cbr") | Some("rar") => Some(Format::Rar),
                _ => None,
            };
        match sniff(path).or(by_extension) {
            Some(Format::Zip) => load_zip(path)?,
            Some(Format::Rar) => load_rar(path)?,
            None => return Err(Error::UnsupportedInput(path.to_path_buf())),
        }
    };
    pages.sort_by(|a, b| natord::compare_ignore_case(&a.name, &b.name));
    if pages.is_empty() {
        return Err(Error::NoPages);
    }
    Ok(pages)
}

#[derive(Clone, Copy)]
enum Format {
    Zip,
    Rar,
}

fn sniff(path: &Path) -> Option<Format> {
    let mut magic = [0u8; 4];
    File::open(path).ok()?.read_exact(&mut magic).ok()?;
    match &magic {
        b"PK\x03\x04" | b"PK\x05\x06" => Some(Format::Zip),
        b"Rar!" => Some(Format::Rar),
        _ => None,
    }
}

fn load_dir(dir: &Path) -> Result<Vec<RawPage>> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(&d)? {
            let p = entry?.path();
            if p.is_dir() {
                stack.push(p);
            } else {
                let name = p.strip_prefix(dir).unwrap_or(&p).to_string_lossy().replace('\\', "/");
                if is_image(&name) {
                    out.push(RawPage { name, data: std::fs::read(&p)? });
                }
            }
        }
    }
    Ok(out)
}

// Each clone has its own logical cursor into the same open archive. Only reading
// the compressed bytes needs the lock. ZIP decoding and CRC checks run in parallel.
#[derive(Clone)]
struct ZipReader<'a> {
    source: &'a Mutex<(BufReader<File>, u64)>,
    length: u64,
    position: u64,
}

impl Seek for ZipReader<'_> {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        self.position = match from {
            SeekFrom::Start(n) => Some(n),
            SeekFrom::Current(n) => self.position.checked_add_signed(n),
            SeekFrom::End(n) => self.length.checked_add_signed(n),
        }
        .ok_or(io::ErrorKind::InvalidInput)?;
        Ok(self.position)
    }
}

impl Read for ZipReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let mut source = self.source.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let (reader, position) = &mut *source;
        if *position != self.position {
            *position = reader.seek(SeekFrom::Start(self.position))?;
        }
        let count = reader.read(buf)?;
        self.position += count as u64;
        *position = self.position;
        Ok(count)
    }
}

fn load_zip(path: &Path) -> Result<Vec<RawPage>> {
    let file = File::open(path)?;
    let length = file.metadata()?.len();
    let source = Mutex::new((BufReader::new(file), 0));
    let zip = zip::ZipArchive::new(ZipReader {
        source: &source,
        length,
        position: 0,
    })?;
    Ok((0..zip.len())
        .into_par_iter()
        .map_init(
            || zip.clone(),
            |zip, i| {
                if !is_image(zip.name_for_index(i)?) {
                    return None;
                }
                // A bad entry must not kill the whole book.
                let mut f = zip.by_index(i).ok()?;
                if f.is_dir() {
                    return None;
                }
                let name = f.name().replace('\\', "/");
                let mut data = Vec::with_capacity(f.size() as usize);
                f.read_to_end(&mut data).ok()?;
                Some(RawPage { name, data })
            },
        )
        .flatten()
        .collect())
}

fn load_rar(path: &Path) -> Result<Vec<RawPage>> {
    let rar = |e: unrar::error::UnrarError| Error::Rar(e.to_string());
    let mut archive = unrar::Archive::new(path).open_for_processing().map_err(rar)?;
    let mut out = Vec::new();
    while let Some(header) = archive.read_header().map_err(rar)? {
        let name = header.entry().filename.to_string_lossy().replace('\\', "/");
        if header.entry().is_file() && is_image(&name) {
            let (data, next) = header.read().map_err(rar)?;
            out.push(RawPage { name, data });
            archive = next;
        } else {
            archive = header.skip().map_err(rar)?;
        }
    }
    Ok(out)
}
