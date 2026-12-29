//! Fixed-layout, right-to-left EPUB3 writer (manga). Also carries EPUB2 `ncx`/cover
//! hints because Kobo firmware still looks for them.

use crate::error::Result;
use crate::process::OutPage;
use std::hash::{Hash, Hasher};
use std::io::Write;
use std::path::Path;
use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};

pub struct Meta {
    pub title: String,
    pub author: Option<String>,
    pub lang: String,
    /// Device screen size: every page uses it as viewport so the reader never re-lays out.
    pub width: u32,
    pub height: u32,
}

fn esc(s: &str) -> String {
    let s: String = s.chars().filter(|c| !c.is_control() || matches!(c, '\t' | '\n')).collect();
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Deterministic UUID-shaped id so re-converting the same book keeps its identity on the device.
fn book_id(meta: &Meta, pages: &[OutPage]) -> String {
    let mut h1 = std::collections::hash_map::DefaultHasher::new();
    meta.title.hash(&mut h1);
    pages.len().hash(&mut h1);
    for p in pages {
        p.data.hash(&mut h1);
    }
    let a = h1.finish();
    let mut h2 = std::collections::hash_map::DefaultHasher::new();
    a.hash(&mut h2);
    let b = h2.finish();
    let h = format!("{a:016x}{b:016x}");
    format!("urn:uuid:{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
}

/// ISO-8601 UTC "now" without a time crate (Howard Hinnant's civil-from-days).
fn now_utc() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60)
}

const CSS: &str = "html,body{margin:0;padding:0;width:100%;height:100%;background:#fff}\n\
img{display:block;margin:0;padding:0;width:100%;height:100%;object-fit:contain}\n";

pub fn write(path: &Path, pages: &[OutPage], meta: &Meta) -> Result<()> {
    let id = book_id(meta, pages);
    let title = esc(&meta.title);
    let (w0, h0) = (meta.width, meta.height);
    let lang = if meta.lang.trim().is_empty() { "und" } else { meta.lang.trim() };

    let mut zw = ZipWriter::new(std::io::BufWriter::new(std::fs::File::create(path)?));
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    // `mimetype` must be the first entry and uncompressed.
    zw.start_file("mimetype", stored)?;
    zw.write_all(b"application/epub+zip")?;

    zw.start_file("META-INF/container.xml", deflated)?;
    zw.write_all(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
<rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles>
</container>"#,
    )?;

    zw.start_file("OEBPS/style.css", deflated)?;
    zw.write_all(CSS.as_bytes())?;

    let mut manifest = String::new();
    let mut spine = String::new();
    for (i, p) in pages.iter().enumerate() {
        let n = i + 1;
        let img = format!("Images/{n:05}.{}", p.ext);
        let page = format!("Text/{n:05}.xhtml");

        zw.start_file(format!("OEBPS/{img}"), stored)?;
        zw.write_all(&p.data)?;

        zw.start_file(format!("OEBPS/{page}"), deflated)?;
        write!(
            zw,
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops">
<head><title>Page {n}</title><meta name="viewport" content="width={w0}, height={h0}"/><link rel="stylesheet" type="text/css" href="../style.css"/></head>
<body><img alt="" src="../{img}"/></body>
</html>"#,
        )?;

        let cover = if i == 0 { r#" properties="cover-image""# } else { "" };
        manifest.push_str(&format!(
            "<item id=\"img{n}\" href=\"{img}\" media-type=\"image/jpeg\"{cover}/>\n<item id=\"p{n}\" href=\"{page}\" media-type=\"application/xhtml+xml\"/>\n"
        ));
        spine.push_str(&format!("<itemref idref=\"p{n}\"/>\n"));
    }

    zw.start_file("OEBPS/nav.xhtml", deflated)?;
    write!(
        zw,
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops">
<head><title>{title}</title></head>
<body><nav epub:type="toc" id="toc"><ol><li><a href="Text/00001.xhtml">{title}</a></li></ol></nav></body>
</html>"#
    )?;

    zw.start_file("OEBPS/toc.ncx", deflated)?;
    write!(
        zw,
        r#"<?xml version="1.0" encoding="UTF-8"?>
<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1">
<head><meta name="dtb:uid" content="{id}"/><meta name="dtb:depth" content="1"/></head>
<docTitle><text>{title}</text></docTitle>
<navMap><navPoint id="n1" playOrder="1"><navLabel><text>{title}</text></navLabel><content src="Text/00001.xhtml"/></navPoint></navMap>
</ncx>"#
    )?;

    let creator = meta.author.as_deref().map(|a| format!("<dc:creator>{}</dc:creator>\n", esc(a))).unwrap_or_default();
    zw.start_file("OEBPS/content.opf", deflated)?;
    write!(
        zw,
        r#"<?xml version="1.0" encoding="UTF-8"?>
<package version="3.0" unique-identifier="bookid" xmlns="http://www.idpf.org/2007/opf" prefix="rendition: http://www.idpf.org/vocab/rendition/#">
<metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
<dc:identifier id="bookid">{id}</dc:identifier>
<dc:title>{title}</dc:title>
{creator}<dc:language>{lang}</dc:language>
<meta property="dcterms:modified">{modified}</meta>
<meta property="rendition:layout">pre-paginated</meta>
<meta property="rendition:orientation">auto</meta>
<meta property="rendition:spread">none</meta>
<meta name="cover" content="img1"/>
<meta name="fixed-layout" content="true"/>
<meta name="original-resolution" content="{w0}x{h0}"/>
</metadata>
<manifest>
<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>
<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>
<item id="css" href="style.css" media-type="text/css"/>
{manifest}</manifest>
<spine toc="ncx" page-progression-direction="rtl">
{spine}</spine>
</package>"#,
        lang = esc(lang),
        modified = now_utc(),
    )?;

    zw.finish()?;
    Ok(())
}
