//! Book-wide margin cropping.
//!
//! Cropping every page on its own makes the art jump in size from page to page once the
//! pages are fitted to the screen. Instead we measure a sample of pages, derive ONE crop box
//! (as fractions of the page, so scans of different sizes agree) and apply it to every page.
//! A page whose content sticks out of that box keeps its own content, so nothing is clipped.

use image::{DynamicImage, GrayImage};

/// Differences from the background above this (0-255) count as content.
const CONTENT_THRESHOLD: i32 = 24;
/// Never crop away more than this share of the page area on average (safety net).
const MIN_KEPT_AREA: f32 = 0.60;
/// Fraction of sampled pages whose content must fit entirely inside the book crop.
const COVERAGE: f32 = 0.90;
/// Pixels of breathing room kept around detected content.
const SAFETY_PX: u32 = 4;

/// Inclusive pixel rectangle `[left, right] x [top, bottom]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub left: u32,
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
}

impl Rect {
    pub fn width(&self) -> u32 {
        self.right - self.left + 1
    }
    pub fn height(&self) -> u32 {
        self.bottom - self.top + 1
    }
    fn union(self, other: Rect) -> Rect {
        Rect {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }
}

/// Margins as a fraction of the page size: how much to remove on each side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BookCrop {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

/// What was measured on one page.
#[derive(Debug, Clone, Copy)]
pub struct PageMeasure {
    pub size: (u32, u32),
    pub content: Rect,
}

/// Estimate the background level from the four corners.
pub fn background(gray: &GrayImage) -> u8 {
    let (w, h) = gray.dimensions();
    let mut c = [
        gray.get_pixel(0, 0).0[0],
        gray.get_pixel(w - 1, 0).0[0],
        gray.get_pixel(0, h - 1).0[0],
        gray.get_pixel(w - 1, h - 1).0[0],
    ];
    c.sort_unstable();
    ((c[1] as u16 + c[2] as u16) / 2) as u8
}

/// Bounding box of everything that differs from the background, or `None` for blank pages.
pub fn content_bbox(img: &DynamicImage) -> Option<Rect> {
    use image::GenericImageView;
    let (w, h) = img.dimensions();
    if w < 32 || h < 32 {
        return None;
    }
    let converted;
    let g = match img.as_luma8() {
        Some(gray) => gray,
        None => {
            converted = img.to_luma8();
            &converted
        }
    };
    let bg = background(g) as i32;
    let differs = |x: u32, y: u32| (g.get_pixel(x, y).0[0] as i32 - bg).abs() > CONTENT_THRESHOLD;
    let row = |y: u32| (0..w).step_by(2).any(|x| differs(x, y));
    let col = |x: u32| (0..h).step_by(2).any(|y| differs(x, y));
    let top = (0..h).find(|&y| row(y))?;
    let bottom = (0..h).rev().find(|&y| row(y))?;
    let left = (0..w).find(|&x| col(x))?;
    let right = (0..w).rev().find(|&x| col(x))?;
    Some(Rect {
        left: left.saturating_sub(SAFETY_PX),
        top: top.saturating_sub(SAFETY_PX),
        right: (right + SAFETY_PX).min(w - 1),
        bottom: (bottom + SAFETY_PX).min(h - 1),
    })
}

/// Pick the book crop from measured pages. Spreads must be filtered out by the caller.
/// Returns `None` when there is too little to crop or too little data to be trusted.
pub fn plan(measures: &[PageMeasure]) -> Option<BookCrop> {
    if measures.len() < 3 {
        return None;
    }
    // Per side, the margin that COVERAGE of the pages can afford to lose: the (1-COVERAGE)
    // quantile of the per-page margin fractions (small margins are the binding ones).
    let side = |f: &dyn Fn(&PageMeasure) -> f32| -> f32 {
        let mut v: Vec<f32> = measures.iter().map(f).collect();
        v.sort_by(|a, b| a.total_cmp(b));
        let idx = ((v.len() as f32 * (1.0 - COVERAGE)).floor() as usize).min(v.len() - 1);
        v[idx].max(0.0)
    };
    let crop = BookCrop {
        left: side(&|m| m.content.left as f32 / m.size.0 as f32),
        top: side(&|m| m.content.top as f32 / m.size.1 as f32),
        right: side(&|m| (m.size.0 - 1 - m.content.right) as f32 / m.size.0 as f32),
        bottom: side(&|m| (m.size.1 - 1 - m.content.bottom) as f32 / m.size.1 as f32),
    };
    let kept = (1.0 - crop.left - crop.right) * (1.0 - crop.top - crop.bottom);
    // Cropping less than 3% of the area is not worth the risk.
    if !(MIN_KEPT_AREA..=0.97).contains(&kept) {
        return None;
    }
    Some(crop)
}

impl BookCrop {
    /// The crop rectangle for a page of `size`, widened to contain `own_content` so that
    /// content outside the book crop is never cut.
    pub fn rect_for(&self, size: (u32, u32), own_content: Option<Rect>) -> Rect {
        let (w, h) = size;
        let book = Rect {
            left: (self.left * w as f32).floor() as u32,
            top: (self.top * h as f32).floor() as u32,
            right: w - 1 - (self.right * w as f32).floor() as u32,
            bottom: h - 1 - (self.bottom * h as f32).floor() as u32,
        };
        match own_content {
            Some(c) => book.union(c),
            None => book,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Luma, RgbImage};

    fn page(w: u32, h: u32, ink: (u32, u32, u32, u32)) -> DynamicImage {
        let mut g = GrayImage::from_pixel(w, h, Luma([255]));
        for y in ink.1..=ink.3 {
            for x in ink.0..=ink.2 {
                g.put_pixel(x, y, Luma([0]));
            }
        }
        DynamicImage::ImageLuma8(g)
    }

    #[test]
    fn bbox_finds_ink_with_safety_margin() {
        let r = content_bbox(&page(200, 300, (40, 50, 150, 250))).unwrap();
        assert_eq!(r, Rect { left: 36, top: 46, right: 154, bottom: 254 });
    }

    #[test]
    fn blank_page_has_no_bbox() {
        assert!(content_bbox(&DynamicImage::ImageRgb8(RgbImage::new(100, 100))).is_none());
    }

    #[test]
    fn book_crop_ignores_a_full_bleed_outlier() {
        let m = |ink| PageMeasure { size: (200, 300), content: content_bbox(&page(200, 300, ink)).unwrap() };
        let mut pages: Vec<_> = (0..19).map(|_| m((20, 30, 180, 270))).collect();
        pages.push(m((6, 6, 193, 293))); // near-full-bleed page must not disable cropping
        let crop = plan(&pages).unwrap();
        assert!(crop.left > 0.07 && crop.top > 0.07, "{crop:?}");
    }

    #[test]
    fn own_content_is_never_clipped() {
        let crop = BookCrop { left: 0.2, top: 0.1, right: 0.2, bottom: 0.1 };
        let own = Rect { left: 10, top: 5, right: 190, bottom: 290 };
        let r = crop.rect_for((200, 300), Some(own));
        assert_eq!((r.left, r.top, r.right, r.bottom), (10, 5, 190, 290));
    }

    #[test]
    fn too_little_to_crop_returns_none() {
        let m = PageMeasure { size: (200, 300), content: Rect { left: 1, top: 1, right: 198, bottom: 298 } };
        assert!(plan(&[m, m, m, m]).is_none());
    }
}
