use std::f64::consts::TAU;
use std::io::Cursor;

use image::{DynamicImage, GrayImage, ImageFormat, Luma, Rgb, RgbImage};
use kcc_core::rainbow::{erase_grayscale, erase_rgb};
use kcc_core::{process::process_page, Options, Profile};

const SIZE: u32 = 64;

// Quarter-cycle waves along both axes give a radial frequency of sqrt(2)/4.
fn diagonal(x: u32, y: u32) -> i16 {
    [1, -1, -1, 1][((x + y) % 4) as usize]
}

fn gradient(x: u32) -> i16 {
    128 + (32.0 * (TAU * f64::from(x) / f64::from(SIZE)).cos()).round() as i16
}

#[test]
fn flat_images_keep_their_original_values() {
    let gray = GrayImage::from_pixel(31, 33, Luma([137]));
    let rgb = RgbImage::from_pixel(31, 33, Rgb([63, 117, 204]));
    let mut filtered_gray = gray.clone();
    let mut filtered_rgb = rgb.clone();

    erase_grayscale(&mut filtered_gray);
    erase_rgb(&mut filtered_rgb);

    assert_eq!(filtered_gray, gray);
    assert_eq!(filtered_rgb, rgb);
}

#[test]
fn diagonal_patterns_are_attenuated_while_the_gradient_is_preserved() {
    for sign in [1, -1] {
        let pattern = |x, y| diagonal(x, if sign == 1 { y } else { SIZE - y });
        let mut page = GrayImage::from_fn(SIZE, SIZE, |x, y| {
            Luma([(gradient(x) + 40 * pattern(x, y)) as u8])
        });

        erase_grayscale(&mut page);

        let pixels = f64::from(SIZE * SIZE);
        let residual: f64 = page
            .enumerate_pixels()
            .map(|(x, y, p)| f64::from((i16::from(p[0]) - gradient(x)) * pattern(x, y)))
            .sum::<f64>()
            / pixels;
        assert!(
            residual.abs() <= 8.0,
            "remaining diagonal amplitude: {residual}"
        );

        for x in 0..SIZE {
            let mean = (0..SIZE).map(|y| f64::from(page[(x, y)][0])).sum::<f64>() / f64::from(SIZE);
            assert!(
                (mean - f64::from(gradient(x))).abs() <= 2.0,
                "gradient at column {x}: {mean}"
            );
        }
    }
}

#[test]
fn filtering_rgb_attenuates_luma_and_preserves_chroma() {
    let input = RgbImage::from_fn(SIZE, SIZE, |x, y| {
        let y_variation = 30 * diagonal(x, y);
        let color = if x < SIZE / 2 {
            [155, 110, 75]
        } else {
            [90, 150, 140]
        };
        Rgb(color.map(|channel| (channel + y_variation) as u8))
    });
    let mut filtered = input.clone();

    erase_rgb(&mut filtered);

    let mut diagonal_luma = 0.0;
    for (x, y, after) in filtered.enumerate_pixels() {
        let [r, g, b] = after.0.map(f64::from);
        let [before_r, before_g, before_b] = input[(x, y)].0.map(f64::from);
        let (dr, dg, db) = (r - before_r, g - before_g, b - before_b);
        let du = -0.14713 * dr - 0.28886 * dg + 0.436 * db;
        let dv = 0.615 * dr - 0.51499 * dg - 0.10001 * db;
        assert!(
            du.abs() <= 2.0 && dv.abs() <= 2.0,
            "chroma shift at ({x}, {y}): ({du}, {dv})"
        );
        diagonal_luma += (0.299 * r + 0.587 * g + 0.114 * b) * f64::from(diagonal(x, y));
    }
    let amplitude = diagonal_luma.abs() / f64::from(SIZE * SIZE);
    assert!(amplitude <= 6.0, "remaining luma amplitude: {amplitude}");
}

#[test]
fn single_row_and_column_images_are_unchanged() {
    for (width, height) in [(1, 37), (37, 1)] {
        let gray = GrayImage::from_fn(width, height, |x, y| Luma([((x + y) * 7) as u8]));
        let rgb = RgbImage::from_fn(width, height, |x, y| Rgb([200, ((x + y) * 7) as u8, 77]));
        let mut filtered_gray = gray.clone();
        let mut filtered_rgb = rgb.clone();

        erase_grayscale(&mut filtered_gray);
        erase_rgb(&mut filtered_rgb);

        assert_eq!(filtered_gray, gray);
        assert_eq!(filtered_rgb, rgb);
    }
}

#[test]
fn conversion_filters_after_resize_unless_disabled() {
    let input = GrayImage::from_fn(2 * SIZE, 2 * SIZE, |x, y| {
        let phase = TAU * f64::from(x + y) / 8.0;
        Luma([(128.0 + 48.0 * phase.cos()).round() as u8])
    });
    let mut png = Cursor::new(Vec::new());
    DynamicImage::ImageLuma8(input)
        .write_to(&mut png, ImageFormat::Png)
        .unwrap();
    let profile = Profile {
        id: "test",
        name: "Test",
        width: SIZE,
        height: SIZE,
        color: false,
    };
    let enabled = Options {
        crop: false,
        ..Options::default()
    };
    let disabled = Options {
        erase_rainbow: false,
        ..enabled.clone()
    };

    let diagonal_amplitude = |options| {
        let pages = process_page(png.get_ref(), &profile, options, None).unwrap();
        assert_eq!(pages.len(), 1);
        let output = image::load_from_memory(&pages[0].data).unwrap().to_luma8();
        assert_eq!(output.dimensions(), (SIZE, SIZE));
        let (sin, cos) = output
            .enumerate_pixels()
            .fold((0.0, 0.0), |(s, c), (x, y, p)| {
                let phase = TAU * f64::from(x + y) / 4.0;
                let luma = f64::from(p[0]);
                (s + luma * phase.sin(), c + luma * phase.cos())
            });
        2.0 * sin.hypot(cos) / f64::from(SIZE * SIZE)
    };

    // The source frequency is below the cutoff and doubles when the page is resized.
    let unfiltered = diagonal_amplitude(&disabled);
    let filtered = diagonal_amplitude(&enabled);
    assert!(
        unfiltered > 15.0,
        "unfiltered diagonal amplitude: {unfiltered}"
    );
    assert!(
        filtered <= 0.2 * unfiltered,
        "{unfiltered} attenuated to {filtered}"
    );
}
