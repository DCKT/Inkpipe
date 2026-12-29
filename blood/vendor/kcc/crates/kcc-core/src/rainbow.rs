use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Arc, Mutex, OnceLock};

use image::{GrayImage, RgbImage};
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};
use rustfft::{num_complex::Complex32, Fft, FftPlanner};

const ATTENUATION: f32 = 0.10;
const MIN_FREQUENCY: f64 = 0.30;
const TILE_WIDTH: usize = 16;

/// Attenuate high-frequency diagonal patterns in an 8-bit grayscale image.
pub fn erase_grayscale(image: &mut GrayImage) {
    filter(image.dimensions(), image.as_mut(), 1, ATTENUATION);
}

/// Attenuate high-frequency diagonal patterns in the luma of an 8-bit RGB image.
pub fn erase_rgb(image: &mut RgbImage) {
    filter(image.dimensions(), image.as_mut(), 3, ATTENUATION);
}

fn filter((width, height): (u32, u32), pixels: &mut [u8], channels: usize, attenuation: f32) {
    if width <= 1 || height <= 1 {
        return;
    }
    // A uniform page repeats its first pixel at every pixel offset.
    if pixels[channels..] == pixels[..pixels.len() - channels] {
        return;
    }

    let plan = plan_for(width as usize, height as usize);
    WORKSPACE.with_borrow_mut(|workspace| plan.filter(pixels, channels, attenuation, workspace));
}

struct Plans {
    row: RealFftPlanner<f32>,
    column: FftPlanner<f32>,
    by_size: HashMap<(usize, usize), Arc<Plan>>,
}

fn plan_for(width: usize, height: usize) -> Arc<Plan> {
    static CACHE: OnceLock<Mutex<Plans>> = OnceLock::new();
    let mut plans = CACHE
        .get_or_init(|| {
            Mutex::new(Plans {
                row: RealFftPlanner::new(),
                column: FftPlanner::new(),
                by_size: HashMap::new(),
            })
        })
        .lock()
        .unwrap();
    let Plans {
        row,
        column,
        by_size,
    } = &mut *plans;
    Arc::clone(by_size.entry((width, height)).or_insert_with(|| {
        // Transform at a 7-smooth size: lengths with a large prime factor (1264 = 16 * 79)
        // fall back to slow FFT algorithms. The padding is edge-replicated and cropped away.
        let (fast_width, fast_height) = (fast_len(width), fast_len(height));
        Arc::new(Plan {
            width,
            height,
            row_forward: row.plan_fft_forward(fast_width),
            row_inverse: row.plan_fft_inverse(fast_width),
            column_forward: column.plan_fft_forward(fast_height),
            column_inverse: column.plan_fft_inverse(fast_height),
            mask: diagonal_mask(fast_width, fast_height),
        })
    }))
}

/// Smallest length >= `n` whose only prime factors are 2, 3, 5 and 7.
fn fast_len(n: usize) -> usize {
    (n..)
        .find(|&m| {
            let mut m = m;
            for p in [2, 3, 5, 7] {
                while m % p == 0 {
                    m /= p;
                }
            }
            m == 1
        })
        .unwrap()
}

struct Plan {
    /// Image size; the transforms run at the padded size of `row_forward`/`column_forward`.
    width: usize,
    height: usize,
    row_forward: Arc<dyn RealToComplex<f32>>,
    row_inverse: Arc<dyn ComplexToReal<f32>>,
    column_forward: Arc<dyn Fft<f32>>,
    column_inverse: Arc<dyn Fft<f32>>,
    mask: Vec<[Range<usize>; 2]>,
}

#[derive(Default)]
struct Workspace {
    row: Vec<f32>,
    spectrum: Vec<Complex32>,
    tile: Vec<Complex32>,
    scratch: Vec<Complex32>,
}

thread_local! {
    static WORKSPACE: RefCell<Workspace> = RefCell::new(Workspace::default());
}

impl Plan {
    fn filter(
        &self,
        pixels: &mut [u8],
        channels: usize,
        attenuation: f32,
        workspace: &mut Workspace,
    ) {
        let (width, height) = (self.width, self.height);
        let (padded_width, padded_height) = (self.row_forward.len(), self.column_forward.len());
        let spectrum_width = self.mask.len();
        let Workspace {
            row,
            spectrum,
            tile,
            scratch,
        } = workspace;
        let scratch_len = self
            .row_forward
            .get_scratch_len()
            .max(self.row_inverse.get_scratch_len())
            .max(self.column_forward.get_inplace_scratch_len())
            .max(self.column_inverse.get_inplace_scratch_len());
        row.resize(padded_width, 0.0);
        spectrum.resize(spectrum_width * padded_height, Complex32::default());
        tile.resize(
            TILE_WIDTH.min(spectrum_width) * padded_height,
            Complex32::default(),
        );
        scratch.resize(scratch_len, Complex32::default());

        let row_bytes = width * channels;
        for (input, bins) in pixels
            .chunks_exact(row_bytes)
            .zip(spectrum.chunks_exact_mut(spectrum_width))
        {
            read_luma(input, &mut row[..width], channels);
            let edge = row[width - 1];
            row[width..].fill(edge);
            self.row_forward
                .process_with_scratch(row, bins, scratch)
                .unwrap();
        }
        // Padding rows repeat the last image row, so their spectrum is identical.
        let last = (height - 1) * spectrum_width;
        for y in height..padded_height {
            spectrum.copy_within(last..last + spectrum_width, y * spectrum_width);
        }

        self.filter_columns(spectrum, tile, scratch, attenuation);

        let scale = 1.0 / padded_width as f32;
        for (output, bins) in pixels
            .chunks_exact_mut(row_bytes)
            .zip(spectrum.chunks_exact_mut(spectrum_width))
        {
            // These bins are real in the row spectrum. Clear residual FFT noise.
            bins[0].im = 0.0;
            if padded_width.is_multiple_of(2) {
                bins[spectrum_width - 1].im = 0.0;
            }
            self.row_inverse
                .process_with_scratch(bins, row, scratch)
                .unwrap();
            write_luma(output, &row[..width], channels, scale);
        }
    }

    fn filter_columns(
        &self,
        spectrum: &mut [Complex32],
        tile: &mut [Complex32],
        scratch: &mut [Complex32],
        attenuation: f32,
    ) {
        let height = self.column_forward.len();
        let scale = 1.0 / height as f32;
        let spectrum_width = self.mask.len();
        // Transpose a block at a time so column FFTs get contiguous input.
        for (block, mask) in self.mask.chunks(TILE_WIDTH).enumerate() {
            if mask.iter().flatten().all(Range::is_empty) {
                continue;
            }
            let start = block * TILE_WIDTH;
            let end = start + mask.len();
            for (y, row) in spectrum.chunks_exact(spectrum_width).enumerate() {
                for (x, &bin) in row[start..end].iter().enumerate() {
                    tile[x * height + y] = bin;
                }
            }
            for (column, ranges) in tile.chunks_exact_mut(height).zip(mask) {
                if ranges.iter().all(Range::is_empty) {
                    continue;
                }
                self.column_forward.process_with_scratch(column, scratch);
                for range in ranges {
                    for bin in &mut column[range.clone()] {
                        *bin *= attenuation;
                    }
                }
                self.column_inverse.process_with_scratch(column, scratch);
                for bin in column {
                    *bin *= scale;
                }
            }
            for (y, row) in spectrum.chunks_exact_mut(spectrum_width).enumerate() {
                for (x, bin) in row[start..end].iter_mut().enumerate() {
                    *bin = tile[x * height + y];
                }
            }
        }
    }
}

fn diagonal_mask(width: usize, height: usize) -> Vec<[Range<usize>; 2]> {
    // The real FFT contains fx >= 0. Reflecting fy folds both diagonal bands
    // onto the inclusive 35° to 55° interval.
    let low_slope = 35.0_f64.to_radians().tan();
    let high_slope = 55.0_f64.to_radians().tan();
    (0..=width / 2)
        .map(|x| {
            let fx = x as f64 / width as f64;
            let mut selected = (1..=height / 2).filter(|&y| {
                let fy = y as f64 / height as f64;
                fy >= fx * low_slope
                    && fy <= fx * high_slope
                    && fx * fx + fy * fy >= MIN_FREQUENCY * MIN_FREQUENCY
            });
            let Some(first) = selected.next() else {
                return [0..0, 0..0];
            };
            let last = selected.next_back().unwrap_or(first);
            // fftfreq puts the even-height Nyquist bin on the negative side.
            [
                first..(last + 1).min(height.div_ceil(2)),
                height - last..height - first + 1,
            ]
        })
        .collect()
}

fn read_luma(pixels: &[u8], row: &mut [f32], channels: usize) {
    if channels == 1 {
        for (y, &luma) in row.iter_mut().zip(pixels) {
            *y = f32::from(luma);
        }
    } else {
        for (y, rgb) in row.iter_mut().zip(pixels.as_chunks::<3>().0) {
            let r = f32::from(rgb[0]);
            let g = f32::from(rgb[1]);
            let b = f32::from(rgb[2]);
            *y = 0.299 * r + 0.587 * g + 0.114 * b;
        }
    }
}

fn write_luma(pixels: &mut [u8], row: &[f32], channels: usize, scale: f32) {
    if channels == 1 {
        for (luma, &y) in pixels.iter_mut().zip(row) {
            *luma = to_byte(y * scale);
        }
    } else {
        // Individual channel loads and stores let LLVM vectorize across pixels.
        for (rgb, &y) in pixels.as_chunks_mut::<3>().0.iter_mut().zip(row) {
            // Recover chroma from the original RGB row, which is still intact.
            let r = f32::from(rgb[0]);
            let g = f32::from(rgb[1]);
            let b = f32::from(rgb[2]);
            let u = -0.14713 * r - 0.28886 * g + 0.436 * b;
            let v = 0.615 * r - 0.51499 * g - 0.10001 * b;
            let y = (y * scale).clamp(0.0, 255.0);
            rgb[0] = to_byte(y + 1.13983 * v);
            rgb[1] = to_byte(y - 0.39465 * u - 0.58060 * v);
            rgb[2] = to_byte(y + 2.03211 * u);
        }
    }
}

fn to_byte(value: f32) -> u8 {
    // The float-to-byte cast saturates at both ends.
    (value + 0.5) as u8
}

#[cfg(test)]
mod tests {
    use super::filter;

    #[test]
    fn identity_mask_round_trips_within_one_level() {
        for (width, height) in [(31, 24), (32, 25)] {
            let input: Vec<u8> = (0..width * height)
                .map(|i| (i * 73 + i / width * 19) as u8)
                .collect();
            let mut output = input.clone();

            filter((width, height), &mut output, 1, 1.0);

            for (index, (&before, &after)) in input.iter().zip(&output).enumerate() {
                assert!(
                    before.abs_diff(after) <= 1,
                    "{width}x{height} pixel {index}: {before} became {after}"
                );
            }
        }
    }
}
