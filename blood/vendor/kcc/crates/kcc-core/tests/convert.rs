use std::fs::{self, File};
use std::io::{self, Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use image::{ColorType, DynamicImage, ImageFormat, Rgb, RgbImage};
use kcc_core::{convert, error::Error, Options, Profile};
use zip::{write::SimpleFileOptions, ZipArchive, ZipWriter};

const PROFILE: Profile = Profile {
    id: "test",
    name: "Grayscale test profile",
    width: 48,
    height: 64,
    color: false,
};

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

        loop {
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("kcc-convert-{}-{id}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("could not create fixture directory {path:?}: {error}"),
            }
        }
    }

    fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn png(image: RgbImage) -> Vec<u8> {
    let mut buffer = Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(image)
        .write_to(&mut buffer, ImageFormat::Png)
        .unwrap();
    buffer.into_inner()
}

fn solid_page(luma: u8) -> Vec<u8> {
    png(RgbImage::from_pixel(48, 64, Rgb([luma; 3])))
}

fn write_cbz(path: &Path, entries: &[(&str, &[u8])]) {
    let mut archive = ZipWriter::new(File::create(path).unwrap());
    for &(name, data) in entries {
        archive
            .start_file(name, SimpleFileOptions::default())
            .unwrap();
        archive.write_all(data).unwrap();
    }
    archive.finish().unwrap();
}

fn read_pages(path: &Path) -> Vec<DynamicImage> {
    let mut archive = ZipArchive::new(File::open(path).unwrap()).unwrap();
    (0..archive.len())
        .map(|index| {
            let mut entry = archive.by_index(index).unwrap();
            let mut data = Vec::new();
            entry.read_to_end(&mut data).unwrap();
            image::load_from_memory(&data)
                .unwrap_or_else(|error| panic!("could not decode {}: {error}", entry.name()))
        })
        .collect()
}

fn assert_page_tones(pages: &[DynamicImage], expected: &[u8]) {
    assert_eq!(pages.len(), expected.len());
    for (index, (page, &tone)) in pages.iter().zip(expected).enumerate() {
        // The output JPEGs are lossy.
        assert!(
            page.to_luma8()
                .pixels()
                .all(|pixel| pixel[0].abs_diff(tone) <= 5),
            "output page {} should have tone {tone}",
            index + 1
        );
    }
}

#[test]
fn cbz_pages_sort_naturally() {
    let directory = TempDir::new();
    let input = directory.join("input.cbz");
    let output = directory.join("output.cbz");
    write_cbz(
        &input,
        &[
            ("10.png", &solid_page(200)),
            ("1.png", &solid_page(40)),
            ("2.png", &solid_page(120)),
        ],
    );

    let report = convert(&input, &output, &PROFILE, &Options::default(), || {}).unwrap();

    assert_eq!(report.pages_in, 3);
    assert_eq!(report.pages_out, 3);
    assert!(report.failed.is_empty());
    assert_page_tones(&read_pages(&output), &[40, 120, 200]);
}

#[test]
fn landscape_page_splits_with_right_half_first() {
    let directory = TempDir::new();
    let input = directory.join("input.cbz");
    let output = directory.join("output.cbz");
    let spread = png(RgbImage::from_fn(96, 64, |x, _| {
        Rgb([if x < 48 { 40 } else { 200 }; 3])
    }));
    // Page 1 is never split (wraparound covers), so put a portrait cover first.
    let cover = png(RgbImage::from_fn(64, 96, |_, _| Rgb([120; 3])));
    write_cbz(&input, &[("1.png", &cover), ("2.png", &spread)]);

    let report = convert(&input, &output, &PROFILE, &Options::default(), || {}).unwrap();

    assert_eq!(report.pages_in, 2);
    assert_eq!(report.pages_out, 3);
    assert!(report.failed.is_empty());
    assert_page_tones(&read_pages(&output), &[120, 200, 40]);
}

#[test]
fn landscape_first_page_is_kept_whole() {
    let directory = TempDir::new();
    let input = directory.join("input.cbz");
    let output = directory.join("output.cbz");
    let wide = png(RgbImage::from_fn(96, 64, |_, _| Rgb([90; 3])));
    write_cbz(&input, &[("1.png", &wide)]);

    let report = convert(&input, &output, &PROFILE, &Options::default(), || {}).unwrap();

    assert_eq!(report.pages_out, 1);
}

#[test]
fn garbage_image_is_reported_and_other_pages_convert() {
    let directory = TempDir::new();
    let input = directory.join("input.cbz");
    let output = directory.join("output.cbz");
    write_cbz(
        &input,
        &[
            ("1.png", &solid_page(40)),
            ("2.png", b"garbage"),
            ("3.png", &solid_page(200)),
        ],
    );

    let report = convert(&input, &output, &PROFILE, &Options::default(), || {}).unwrap();

    assert_eq!(report.pages_in, 3);
    assert_eq!(report.pages_out, 2);
    assert_eq!(report.failed.len(), 1);
    let (name, message) = &report.failed[0];
    assert_eq!(name, "2.png");
    assert!(!message.trim().is_empty());
    assert_page_tones(&read_pages(&output), &[40, 200]);
}

#[test]
fn archive_without_valid_images_returns_no_pages() {
    let directory = TempDir::new();
    let output = directory.join("output.cbz");
    for (archive, entry) in [("notes.cbz", "notes.txt"), ("corrupt.cbz", "1.png")] {
        let input = directory.join(archive);
        write_cbz(&input, &[(entry, b"garbage")]);

        let result = convert(&input, &output, &PROFILE, &Options::default(), || {});

        assert!(
            matches!(result, Err(Error::NoPages)),
            "{archive}: {result:?}"
        );
        assert!(!output.exists());
    }
}

#[test]
fn output_pages_fit_the_grayscale_profile() {
    let directory = TempDir::new();
    let input = directory.join("input.cbz");
    let output = directory.join("output.cbz");
    let wide_page = png(RgbImage::from_pixel(96, 104, Rgb([200, 20, 70])));
    let tall_page = png(RgbImage::from_pixel(64, 128, Rgb([20, 200, 70])));
    write_cbz(&input, &[("1.png", &wide_page), ("2.png", &tall_page)]);

    let report = convert(&input, &output, &PROFILE, &Options::default(), || {}).unwrap();

    assert_eq!(report.pages_out, 2);
    assert!(report.failed.is_empty());
    let pages = read_pages(&output);
    assert_eq!(pages.len(), 2);
    for page in pages {
        assert!(page.width() <= PROFILE.width);
        assert!(page.height() <= PROFILE.height);
        assert_eq!(page.color(), ColorType::L8);
    }
}

#[test]
fn parallel_zip_reads_keep_multi_buffer_entries_intact() {
    let directory = TempDir::new();
    let input = directory.join("volume.cbz");
    let mut zip = ZipWriter::new(File::create(&input).unwrap());
    // Incompressible data forces repeated reads from different file offsets.
    let mut state = 17u32;
    let mut expected = Vec::new();
    for i in 0..12 {
        let data: Vec<u8> = (0..100_000 + i)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                state as u8
            })
            .collect();
        let method = if i % 2 == 0 {
            zip::CompressionMethod::Stored
        } else {
            zip::CompressionMethod::Deflated
        };
        zip.start_file(
            format!("{i}.png"),
            SimpleFileOptions::default().compression_method(method),
        )
        .unwrap();
        zip.write_all(&data).unwrap();
        expected.push(data);
    }
    zip.finish().unwrap();
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(4)
        .build()
        .unwrap();
    let pages = pool.install(|| kcc_core::source::load(&input)).unwrap();
    assert_eq!(pages.len(), expected.len());
    for (i, (page, data)) in pages.iter().zip(&expected).enumerate() {
        assert_eq!(page.name, format!("{i}.png"));
        assert!(page.data == *data, "wrong bytes for {}", page.name);
    }
}

#[test]
fn zip_content_is_read_even_when_named_cbr() {
    let directory = TempDir::new();
    let input = directory.join("input.cbr");
    let output = directory.join("output.cbz");
    write_cbz(&input, &[("1.png", &solid_page(40)), ("2.png", &solid_page(120))]);

    let report = convert(&input, &output, &PROFILE, &Options::default(), || {}).unwrap();

    assert_eq!(report.pages_in, 2);
    assert_page_tones(&read_pages(&output), &[40, 120]);
}

#[test]
fn rar_content_named_cbz_is_not_read_as_zip() {
    let directory = TempDir::new();
    let input = directory.join("input.cbz");
    let output = directory.join("output.cbz");
    // Only the RAR4 signature: enough to be sniffed, not a readable archive.
    fs::write(&input, b"Rar!\x1a\x07\x00").unwrap();

    let error = convert(&input, &output, &PROFILE, &Options::default(), || {}).unwrap_err();

    // The ZIP reader would fail with "Could not find EOCD".
    assert!(!matches!(error, Error::Zip(_)), "read as a zip: {error:?}");
}
