use crate::crop::{self, BookCrop, Rect};
use crate::{profile::Profile, rainbow};
use image::{DynamicImage, GenericImageView, ImageBuffer, Luma, Pixel, Rgb};

#[derive(Debug, Clone)]
pub struct Options {
    pub split_spreads: bool,
    pub crop: bool,
    pub erase_rainbow: bool,
    pub jpeg_quality: u8,
    pub title: Option<String>,
    pub author: Option<String>,
    pub lang: String,
}

impl Default for Options {
    fn default() -> Self {
        Self { split_spreads: true, crop: true, erase_rainbow: true, jpeg_quality: 85, title: None, author: None, lang: "ja".into() }
    }
}

pub struct OutPage {
    pub width: u32,
    pub height: u32,
    pub ext: &'static str,
    pub data: Vec<u8>,
}

/// Decode one page and return one or two processed pages (manga: right half first).
/// `book_crop` is the book-wide margin crop (see [`crate::crop`]); halves of a split spread
/// are not cropped.
pub fn process_page(
    data: &[u8],
    profile: &Profile,
    opts: &Options,
    book_crop: Option<&BookCrop>,
) -> Result<Vec<OutPage>, image::ImageError> {
    let img = image::load_from_memory(data)?;
    let (w, h) = img.dimensions();
    if opts.split_spreads && is_spread(w, h) {
        let half = w / 2;
        let halves = [img.crop_imm(half, 0, w - half, h), img.crop_imm(0, 0, half, h)];
        return halves.into_iter().map(|p| encode(finish(p, profile, opts, None), opts)).collect();
    }
    let rect = book_crop.map(|c| c.rect_for((w, h), crop::content_bbox(&img)));
    Ok(vec![encode(finish(img, profile, opts, rect), opts)?])
}

/// A page wider than tall by more than 10% is a double-page spread.
pub fn is_spread(w: u32, h: u32) -> bool {
    w as f32 > h as f32 * 1.1
}

fn corner_colour(img: &DynamicImage) -> [u8; 3] {
    let (w, h) = img.dimensions();
    let px = [img.get_pixel(0, 0), img.get_pixel(w - 1, 0), img.get_pixel(0, h - 1), img.get_pixel(w - 1, h - 1)];
    let median = |c: usize| {
        let mut v = px.map(|p| p.0[c]);
        v.sort_unstable();
        ((v[1] as u16 + v[2] as u16) / 2) as u8
    };
    [median(0), median(1), median(2)]
}

/// Crop, fit to the screen, and centre on a canvas of exactly the screen size, filled with the
/// page's own background colour. Every output page therefore has the same size (stable zoom,
/// one FFT plan) and the book-wide crop keeps the art the same scale from page to page.
fn finish(img: DynamicImage, profile: &Profile, opts: &Options, rect: Option<Rect>) -> DynamicImage {
    let bg = corner_colour(&img);
    let img = match rect {
        Some(r) if (r.width(), r.height()) != img.dimensions() => img.crop_imm(r.left, r.top, r.width(), r.height()),
        _ => img,
    };
    let fitted = crate::resize::fit(img, profile.width, profile.height);
    if profile.color {
        let mut canvas = center(fitted.into_rgb8(), profile, Rgb(bg));
        if opts.erase_rainbow {
            rainbow::erase_rgb(&mut canvas);
        }
        DynamicImage::ImageRgb8(canvas)
    } else {
        let luma = (0.299 * bg[0] as f32 + 0.587 * bg[1] as f32 + 0.114 * bg[2] as f32).round() as u8;
        let mut canvas = center(fitted.into_luma8(), profile, Luma([luma]));
        if opts.erase_rainbow {
            rainbow::erase_grayscale(&mut canvas);
        }
        DynamicImage::ImageLuma8(canvas)
    }
}

fn center<P: Pixel<Subpixel = u8> + 'static>(
    image: ImageBuffer<P, Vec<u8>>,
    profile: &Profile,
    background: P,
) -> ImageBuffer<P, Vec<u8>> {
    let (w, h) = image.dimensions();
    if (w, h) == (profile.width, profile.height) {
        return image;
    }
    debug_assert!(w <= profile.width && h <= profile.height, "fitted page must not exceed the screen");
    let channels = usize::from(P::CHANNEL_COUNT);
    let stride = profile.width as usize * channels;
    let x = ((profile.width - w) / 2) as usize * channels;
    let y = ((profile.height - h) / 2) as usize;
    let mut canvas = ImageBuffer::from_pixel(profile.width, profile.height, background);
    let rows = canvas.as_mut().chunks_exact_mut(stride).skip(y);
    for (dst, src) in rows.zip(image.as_raw().chunks_exact(w as usize * channels)) {
        dst[x..x + src.len()].copy_from_slice(src);
    }
    canvas
}

fn encode(img: DynamicImage, opts: &Options) -> Result<OutPage, image::ImageError> {
    let (width, height) = img.dimensions();
    let mut buf = Vec::new();
    let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, opts.jpeg_quality);
    img.write_with_encoder(enc)?;
    Ok(OutPage { width, height, ext: "jpg", data: buf })
}
