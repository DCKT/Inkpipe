//! Lanczos3 for the common 8-bit scan formats. Finish both passes for one output
//! row while the intermediate samples are in cache.
use image::{imageops::FilterType, DynamicImage, GenericImageView, ImageBuffer, Pixel};

pub(crate) fn fit(image: DynamicImage, width: u32, height: u32) -> DynamicImage {
    let (w, h) = image.dimensions();
    let ratio = (f64::from(width) / f64::from(w)).min(f64::from(height) / f64::from(h));
    let scaled = |n| ((f64::from(n) * ratio).round() as u32).max(1);
    let (fw, fh) = (scaled(w), scaled(h));
    if (w, h) == (fw, fh) {
        return image;
    }
    match image {
        DynamicImage::ImageRgb8(rgb) => DynamicImage::ImageRgb8(resize::<_, 3>(&rgb, fw, fh)),
        DynamicImage::ImageLuma8(gray) => DynamicImage::ImageLuma8(resize::<_, 1>(&gray, fw, fh)),
        DynamicImage::ImageRgba8(rgba) => DynamicImage::ImageRgba8(resize::<_, 4>(&rgba, fw, fh)),
        DynamicImage::ImageLumaA8(gray) => DynamicImage::ImageLumaA8(resize::<_, 2>(&gray, fw, fh)),
        other => other.resize_exact(fw, fh, FilterType::Lanczos3),
    }
}

struct Kernel {
    first: usize,
    weights: Vec<f32>,
}

fn sinc(x: f32) -> f32 {
    if x == 0.0 {
        return 1.0;
    }
    let a = x * std::f32::consts::PI;
    a.sin() / a
}

// Match image::imageops::resize's pixel centres, edge truncation and normalization.
fn kernels(input: u32, output: u32) -> impl Iterator<Item = Kernel> {
    let ratio = input as f32 / output as f32;
    let scale = ratio.max(1.0);
    (0..output).map(move |x| {
        let center = (x as f32 + 0.5) * ratio;
        let first = ((center - 3.0 * scale).floor() as usize).min(input as usize - 1);
        let end = ((center + 3.0 * scale).ceil() as usize).clamp(first + 1, input as usize);
        let mut weights: Vec<_> = (first..end)
            .map(|i| {
                let t = (i as f32 - (center - 0.5)) / scale;
                if t.abs() < 3.0 {
                    sinc(t) * sinc(t / 3.0)
                } else {
                    0.0
                }
            })
            .collect();
        let sum: f32 = weights.iter().sum();
        for w in &mut weights {
            *w /= sum;
        }
        Kernel { first, weights }
    })
}

fn resize<P: Pixel<Subpixel = u8> + 'static, const N: usize>(
    input: &ImageBuffer<P, Vec<u8>>,
    width: u32,
    height: u32,
) -> ImageBuffer<P, Vec<u8>> {
    let stride = input.width() as usize * N;
    let horizontal: Vec<_> = kernels(input.width(), width).collect();
    let mut row = vec![0.0; stride];
    let mut output = ImageBuffer::new(width, height);
    output
        .set_color_space(input.color_space())
        .expect("valid input color space");
    for (dst, kernel) in output
        .as_mut()
        .chunks_exact_mut(width as usize * N)
        .zip(kernels(input.height(), height))
    {
        row.fill(0.0);
        let rows = input.as_raw()[kernel.first * stride..].chunks_exact(stride);
        for (src, weight) in rows.zip(kernel.weights) {
            for (sum, &sample) in row.iter_mut().zip(src) {
                *sum += f32::from(sample) * weight;
            }
        }
        let pixels = row.as_chunks::<N>().0;
        for (pixel, kernel) in dst.as_chunks_mut::<N>().0.iter_mut().zip(&horizontal) {
            let mut sum = [0.0; N];
            for (samples, &weight) in pixels[kernel.first..].iter().zip(&kernel.weights) {
                for c in 0..N {
                    sum[c] += samples[c] * weight;
                }
            }
            *pixel = sum.map(|v| v.round() as u8);
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{GrayImage, Rgb, RgbImage};

    #[test]
    fn matches_lanczos3_for_upscaling_downscaling_and_thin_pages() {
        for (w, h) in [(31, 48), (71, 23), (1, 21), (33, 1)] {
            let rgb = RgbImage::from_fn(w, h, |x, y| {
                Rgb([(x * y) as u8, (x * 53 + y) as u8, (y * 17) as u8])
            });
            let gray = GrayImage::from_fn(w, h, |x, y| image::Luma([(x * 19 + y * 31) as u8]));
            let rgba = image::RgbaImage::from_fn(w, h, |x, y| {
                image::Rgba([x as u8, y as u8, (x * y) as u8, (x * 53 + y) as u8])
            });
            let gray_alpha = image::GrayAlphaImage::from_fn(w, h, |x, y| {
                image::LumaA([(x * y) as u8, (x * 13 + y) as u8])
            });
            for img in [
                DynamicImage::ImageRgb8(rgb),
                DynamicImage::ImageLuma8(gray),
                DynamicImage::ImageRgba8(rgba),
                DynamicImage::ImageLumaA8(gray_alpha),
            ] {
                for (fw, fh) in [(w, h), (64, 79), (13, 9), (1, 1)] {
                    let expected = img.resize(fw, fh, FilterType::Lanczos3);
                    assert_eq!(fit(img.clone(), fw, fh), expected);
                }
            }
        }
    }
}
