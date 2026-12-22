//! Picture engine shared by the window and the MCP server: loading, metadata, histogram,
//! lossless rotation, resizing, renaming and saving.

use image::{imageops, DynamicImage, ImageFormat, Rgba, RgbaImage};
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Extensions IMGV can decode (image crate + resvg). Photos also lists RAW/HEIC/AVIF/JXL,
/// which need platform codecs.
pub const EXTENSIONS: &[&str] = &[
    "jpg", "jpeg", "jpe", "jfif", "png", "gif", "bmp", "dib", "ico", "tif", "tiff", "webp", "tga",
    "pnm", "pbm", "pgm", "ppm", "hdr", "exr", "qoi", "dds", "svg",
];

/// Formats IMGV writes (Save as / Resize / convert).
pub const SAVE_FORMATS: &[&str] = &[
    "jpg", "png", "bmp", "tiff", "webp", "gif", "ico", "tga", "qoi",
];

// up to 1200 % (person's request 2026-12-07; Photos stops at 800 %)
pub const ZOOM_STEPS: [f32; 14] = [
    10., 25., 50., 75., 100., 200., 300., 400., 500., 600., 700., 800., 1000., 1200.,
];
pub const ZOOM_MIN_PERCENT: f32 = 1.0;
pub const ZOOM_MAX_PERCENT: f32 = 1200.0;
pub const SLIDE_MS: u64 = 4000;
pub const MAX_SIDE: u32 = 16384;

pub fn is_supported(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .map(|e| EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// Supported pictures directly in `dir`, sorted by name (case-insensitive), like the filmstrip.
pub fn list_folder(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.is_file() && is_supported(p))
                .collect()
        })
        .unwrap_or_default();
    v.sort_by_key(|p| {
        p.file_name()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default()
    });
    v
}

fn exif_of(path: &Path) -> Option<exif::Exif> {
    let f = std::fs::File::open(path).ok()?;
    exif::Reader::new()
        .read_from_container(&mut std::io::BufReader::new(f))
        .ok()
}

fn orientation(ex: &Option<exif::Exif>) -> u32 {
    ex.as_ref()
        .and_then(|e| e.get_field(exif::Tag::Orientation, exif::In::PRIMARY))
        .and_then(|f| f.value.get_uint(0))
        .unwrap_or(1)
}

fn apply_orientation(img: DynamicImage, o: u32) -> DynamicImage {
    match o {
        2 => img.fliph(),
        3 => img.rotate180(),
        4 => img.flipv(),
        5 => img.rotate90().fliph(),
        6 => img.rotate90(),
        7 => img.rotate270().fliph(),
        8 => img.rotate270(),
        _ => img,
    }
}

pub fn is_svg(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("svg"))
}

/// Decode a picture upright (EXIF orientation applied). SVG is rendered at its own size; the viewer
/// draws the part on screen again at the zoom (`render_svg`), so it stays sharp.
pub fn load(path: &Path) -> Result<DynamicImage, String> {
    if is_svg(path) {
        let tree = svg_tree(path)?;
        let s = tree.size();
        return render_tree(&tree, [0.0, 0.0, s.width(), s.height()], 1.0)
            .map(DynamicImage::ImageRgba8);
    }
    let img = image::ImageReader::open(path)
        .map_err(|e| e.to_string())?
        .with_guessed_format()
        .map_err(|e| e.to_string())?
        .decode()
        .map_err(|e| format!("Sorry, IMGV can't open this file because the format is unsupported, or the file is corrupted. ({e})"))?;
    Ok(apply_orientation(img, orientation(&exif_of(path))))
}

fn svg_tree(path: &Path) -> Result<resvg::usvg::Tree, String> {
    use resvg::usvg;
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    let mut opt = usvg::Options::default();
    opt.resources_dir = path.parent().map(|p| p.to_path_buf());
    opt.fontdb_mut().load_system_fonts();
    usvg::Tree::from_data(&data, &opt).map_err(|e| e.to_string())
}

/// `part` = [x, y, w, h] of the SVG in its own pixels, drawn at `scale` pixels per SVG pixel.
pub fn render_svg(path: &Path, part: [f32; 4], scale: f32) -> Result<RgbaImage, String> {
    render_tree(&svg_tree(path)?, part, scale)
}

fn render_tree(tree: &resvg::usvg::Tree, part: [f32; 4], scale: f32) -> Result<RgbaImage, String> {
    use resvg::tiny_skia;
    let w = ((part[2] * scale).ceil() as u32).clamp(1, MAX_SIDE);
    let h = ((part[3] * scale).ceil() as u32).clamp(1, MAX_SIDE);
    let mut pix = tiny_skia::Pixmap::new(w, h).ok_or("SVG too large")?;
    let t = tiny_skia::Transform::from_row(scale, 0.0, 0.0, scale, -part[0] * scale, -part[1] * scale);
    resvg::render(tree, t, &mut pix.as_mut());
    // tiny-skia stores premultiplied RGBA
    let mut out = RgbaImage::new(w, h);
    for (o, p) in out.pixels_mut().zip(pix.pixels()) {
        let c = p.demultiply();
        *o = Rgba([c.red(), c.green(), c.blue(), c.alpha()]);
    }
    Ok(out)
}

pub fn thumbnail(path: &Path, size: u32) -> Result<RgbaImage, String> {
    if is_svg(path) {
        // drawn at the thumbnail's size, so a tiny SVG is not blown up from a few pixels
        let tree = svg_tree(path)?;
        let s = tree.size();
        let k = size as f32 / s.width().max(s.height());
        return render_tree(&tree, [0.0, 0.0, s.width(), s.height()], k);
    }
    Ok(load(path)?.thumbnail(size, size).to_rgba8())
}

// ---------------------------------------------------------------- metadata

#[derive(Clone, Debug, Default, Serialize)]
pub struct Info {
    pub path: String,
    pub name: String,
    pub folder: String,
    pub format: String,
    pub width: u32,
    pub height: u32,
    pub megapixels: f32,
    pub file_size: u64,
    pub bit_depth: u32,
    pub modified: Option<String>,
    pub date_taken: Option<String>,
    pub manufacturer: Option<String>,
    pub device: Option<String>,
    pub exposure_time: Option<String>,
    pub aperture: Option<String>,
    pub iso: Option<String>,
    pub focal_length: Option<String>,
    pub exposure_bias: Option<String>,
    pub pixel_density: Option<String>,
    pub gps: Option<(f64, f64)>,
    /// every EXIF field, for "Additional information"
    pub extra: Vec<(String, String)>,
}

pub fn info(path: &Path, img: Option<&DynamicImage>) -> Info {
    let meta = std::fs::metadata(path).ok();
    let (w, h, depth) = match img {
        Some(i) => (i.width(), i.height(), bits(i)),
        None => image::image_dimensions(path)
            .map(|(w, h)| (w, h, 0))
            .unwrap_or((0, 0, 0)),
    };
    let ex = exif_of(path);
    let field = |t: exif::Tag| {
        ex.as_ref()
            .and_then(|e| e.get_field(t, exif::In::PRIMARY))
            .map(|f| {
                f.display_value()
                    .with_unit(ex.as_ref().unwrap())
                    .to_string()
                    .trim_matches('"')
                    .to_string()
            })
    };
    let mut extra = Vec::new();
    if let Some(e) = &ex {
        for f in e.fields() {
            if f.ifd_num == exif::In::PRIMARY {
                extra.push((
                    f.tag.to_string(),
                    f.display_value().with_unit(e).to_string(),
                ));
            }
        }
    }
    Info {
        path: path.display().to_string(),
        name: path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        folder: path
            .parent()
            .map(|p| p.display().to_string())
            .unwrap_or_default(),
        format: path
            .extension()
            .map(|e| e.to_string_lossy().to_uppercase())
            .unwrap_or_default(),
        width: w,
        height: h,
        megapixels: (w as f32 * h as f32) / 1_000_000.0,
        file_size: meta.as_ref().map(|m| m.len()).unwrap_or(0),
        bit_depth: depth,
        modified: meta.and_then(|m| m.modified().ok()).map(fmt_time),
        date_taken: field(exif::Tag::DateTimeOriginal).or_else(|| field(exif::Tag::DateTime)),
        manufacturer: field(exif::Tag::Make),
        device: field(exif::Tag::Model),
        exposure_time: field(exif::Tag::ExposureTime),
        aperture: field(exif::Tag::FNumber),
        iso: field(exif::Tag::PhotographicSensitivity),
        focal_length: field(exif::Tag::FocalLength),
        exposure_bias: field(exif::Tag::ExposureBiasValue),
        pixel_density: field(exif::Tag::XResolution).map(|x| format!("{x} dpi")),
        gps: ex.as_ref().and_then(gps_of),
        extra,
    }
}

fn bits(i: &DynamicImage) -> u32 {
    let c = i.color();
    c.bits_per_pixel() as u32
}

fn gps_of(e: &exif::Exif) -> Option<(f64, f64)> {
    let deg = |t: exif::Tag, r: exif::Tag| -> Option<f64> {
        let f = e.get_field(t, exif::In::PRIMARY)?;
        let v = match &f.value {
            exif::Value::Rational(v) if v.len() >= 3 => {
                v[0].to_f64() + v[1].to_f64() / 60.0 + v[2].to_f64() / 3600.0
            }
            _ => return None,
        };
        let s = e
            .get_field(r, exif::In::PRIMARY)
            .map(|f| f.display_value().to_string())
            .unwrap_or_default();
        Some(if s.contains('S') || s.contains('W') {
            -v
        } else {
            v
        })
    };
    Some((
        deg(exif::Tag::GPSLatitude, exif::Tag::GPSLatitudeRef)?,
        deg(exif::Tag::GPSLongitude, exif::Tag::GPSLongitudeRef)?,
    ))
}

/// Local-free UTC formatting (no chrono): "2026-11-22 12:30".
pub fn fmt_time(t: std::time::SystemTime) -> String {
    let secs = t
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    // civil from days (Howard Hinnant)
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02} UTC",
        rem / 3600,
        rem % 3600 / 60
    )
}

pub fn human_size(n: u64) -> String {
    let f = n as f64;
    if f >= 1024.0 * 1024.0 * 1024.0 {
        format!("{:.1} GB", f / 1024f64.powi(3))
    } else if f >= 1024.0 * 1024.0 {
        format!("{:.1} MB", f / 1024f64.powi(2))
    } else if f >= 1024.0 {
        format!("{:.1} KB", f / 1024.0)
    } else {
        format!("{n} B")
    }
}

/// 256-bin histogram of R, G, B and luminance.
pub fn histogram(img: &RgbaImage) -> [[u32; 256]; 4] {
    let mut h = [[0u32; 256]; 4];
    let step = ((img.width() as u64 * img.height() as u64) / 400_000).max(1) as usize;
    for p in img.pixels().step_by(step) {
        let [r, g, b, _] = p.0;
        h[0][r as usize] += 1;
        h[1][g as usize] += 1;
        h[2][b as usize] += 1;
        h[3][((r as u32 * 54 + g as u32 * 183 + b as u32 * 19) >> 8) as usize] += 1;
    }
    h
}

// ---------------------------------------------------------------- saving

pub fn format_of(path: &Path) -> Result<ImageFormat, String> {
    ImageFormat::from_path(path).map_err(|_| format!("IMGV can't save as \"{}\"", path.display()))
}

/// Save keeping alpha where the format can; JPEG gets `quality` (1..100).
pub fn save(img: &DynamicImage, path: &Path, quality: u8) -> Result<(), String> {
    let fmt = format_of(path)?;
    let tmp = path.with_extension(format!(
        "{}.imgv-tmp",
        path.extension().and_then(|e| e.to_str()).unwrap_or("x")
    ));
    let res = (|| -> Result<(), String> {
        let file = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
        let mut wr = std::io::BufWriter::new(file);
        match fmt {
            ImageFormat::Jpeg => {
                let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(
                    &mut wr,
                    quality.clamp(1, 100),
                );
                img.to_rgb8()
                    .write_with_encoder(enc)
                    .map_err(|e| e.to_string())
            }
            ImageFormat::Bmp | ImageFormat::Tga => DynamicImage::ImageRgba8(img.to_rgba8())
                .write_to(&mut wr, fmt)
                .map_err(|e| e.to_string()),
            ImageFormat::Ico => img
                .thumbnail(256, 256)
                .write_to(&mut wr, fmt)
                .map_err(|e| e.to_string()),
            ImageFormat::Gif | ImageFormat::WebP | ImageFormat::Qoi => {
                DynamicImage::ImageRgba8(img.to_rgba8())
                    .write_to(&mut wr, fmt)
                    .map_err(|e| e.to_string())
            }
            _ => img.write_to(&mut wr, fmt).map_err(|e| e.to_string()),
        }
    })();
    match res {
        Ok(()) => std::fs::rename(&tmp, path).map_err(|e| e.to_string()),
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            Err(e)
        }
    }
}

pub fn resize(img: &DynamicImage, w: u32, h: u32) -> DynamicImage {
    img.resize_exact(
        w.clamp(1, MAX_SIDE),
        h.clamp(1, MAX_SIDE),
        imageops::FilterType::Lanczos3,
    )
}

/// EXIF orientation after one more clockwise quarter turn.
pub fn orientation_after_cw(o: u32) -> u32 {
    match o {
        1 => 6,
        6 => 3,
        3 => 8,
        8 => 1,
        2 => 7,
        7 => 4,
        4 => 5,
        5 => 2,
        _ => 6,
    }
}

/// Rotate a file clockwise by `quarters`. JPEGs change only their EXIF orientation (lossless,
/// like Photos); other formats are re-encoded losslessly.
pub fn rotate_file(path: &Path, quarters: u8) -> Result<(), String> {
    let q = quarters % 4;
    if q == 0 {
        return Ok(());
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ["jpg", "jpeg", "jpe", "jfif"].contains(&ext.as_str()) {
        let mut bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        let mut o = orientation(&exif_of(path));
        for _ in 0..q {
            o = orientation_after_cw(o);
        }
        if jpeg_set_orientation(&mut bytes, o as u16) {
            let tmp = path.with_extension("imgv-tmp");
            std::fs::write(&tmp, &bytes).map_err(|e| e.to_string())?;
            return std::fs::rename(&tmp, path).map_err(|e| e.to_string());
        }
    }
    if ext == "svg" {
        return Err("SVG files can't be rotated in place; use Save as.".into());
    }
    let mut img = load(path)?;
    for _ in 0..q {
        img = img.rotate90();
    }
    save(&img, path, 95)
}

/// Patch (or add) the Orientation tag of a JPEG in memory. False when the file's EXIF
/// block exists but has no orientation entry to patch.
pub fn jpeg_set_orientation(b: &mut Vec<u8>, o: u16) -> bool {
    if b.len() < 4 || b[0] != 0xFF || b[1] != 0xD8 {
        return false;
    }
    let mut i = 2;
    while i + 4 <= b.len() && b[i] == 0xFF {
        let marker = b[i + 1];
        let len = u16::from_be_bytes([b[i + 2], b[i + 3]]) as usize;
        if marker == 0xDA || len < 2 {
            break;
        }
        let seg = i + 4;
        if marker == 0xE1 && seg + 14 <= b.len() && &b[seg..seg + 6] == b"Exif\0\0" {
            let t = seg + 6;
            let le = &b[t..t + 2] == b"II";
            let rd16 = |b: &[u8], p: usize| {
                if le {
                    u16::from_le_bytes([b[p], b[p + 1]])
                } else {
                    u16::from_be_bytes([b[p], b[p + 1]])
                }
            };
            let rd32 = |b: &[u8], p: usize| {
                if le {
                    u32::from_le_bytes([b[p], b[p + 1], b[p + 2], b[p + 3]])
                } else {
                    u32::from_be_bytes([b[p], b[p + 1], b[p + 2], b[p + 3]])
                }
            };
            let ifd = t + rd32(b, t + 4) as usize;
            if ifd + 2 > b.len() {
                return false;
            }
            let n = rd16(b, ifd) as usize;
            for k in 0..n {
                let e = ifd + 2 + k * 12;
                if e + 12 > b.len() {
                    return false;
                }
                if rd16(b, e) == 0x0112 {
                    let v = if le { o.to_le_bytes() } else { o.to_be_bytes() };
                    b[e + 8] = v[0];
                    b[e + 9] = v[1];
                    return true;
                }
            }
            return false;
        }
        i = seg + len - 2;
    }
    // no EXIF block: insert a minimal one right after SOI
    let mut tiff = vec![
        b'M', b'M', 0, 42, 0, 0, 0, 8, 0, 1, 0x01, 0x12, 0, 3, 0, 0, 0, 1,
    ];
    tiff.extend_from_slice(&o.to_be_bytes());
    tiff.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
    let mut app1 = vec![0xFF, 0xE1];
    app1.extend_from_slice(&((tiff.len() + 8) as u16).to_be_bytes());
    app1.extend_from_slice(b"Exif\0\0");
    app1.extend_from_slice(&tiff);
    b.splice(2..2, app1);
    true
}

/// Rename keeping the folder; refuses Photos' forbidden characters.
pub fn rename(path: &Path, new_name: &str) -> Result<PathBuf, String> {
    if new_name.trim().is_empty() || new_name.chars().any(|c| "\\/:*?\"<>|".contains(c)) {
        return Err("The file name can't use any of these characters: \\ / : * ? \" < > |".into());
    }
    let mut name = new_name.trim().to_string();
    if Path::new(&name).extension().is_none() {
        if let Some(e) = path.extension() {
            name = format!("{name}.{}", e.to_string_lossy());
        }
    }
    let target = path.with_file_name(name);
    if target.exists() {
        return Err("A file with that name already exists.".into());
    }
    std::fs::rename(path, &target).map_err(|_| "The file couldn't be renamed. It might be open in another app, or the name isn't allowed.".to_string())?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orientation_cycles_and_jpeg_rotation_is_lossless() {
        for o in 1..=8 {
            let mut x = o;
            for _ in 0..4 {
                x = orientation_after_cw(x);
            }
            assert_eq!(x, o);
        }
        let dir = std::env::temp_dir().join(format!("imgv-rot-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("a.jpg");
        DynamicImage::ImageRgba8(RgbaImage::from_pixel(40, 20, Rgba([9, 99, 199, 255])))
            .save(&p)
            .unwrap();
        let before = std::fs::read(&p).unwrap().len();
        rotate_file(&p, 1).unwrap();
        assert_eq!(load(&p).unwrap().width(), 20);
        rotate_file(&p, 1).unwrap(); // second turn patches the tag just added
        assert_eq!(load(&p).unwrap().width(), 40);
        assert_eq!(std::fs::read(&p).unwrap().len(), before + 36);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rename_refuses_bad_names() {
        assert!(rename(Path::new("x.png"), "a:b").is_err());
    }

    #[test]
    fn histogram_counts_and_human_size() {
        let img = RgbaImage::from_pixel(10, 10, Rgba([255, 0, 0, 255]));
        let h = histogram(&img);
        assert_eq!(h[0][255], 100);
        assert_eq!(h[1][0], 100);
        assert_eq!(human_size(1536), "1.5 KB");
        assert_eq!(resize(&DynamicImage::ImageRgba8(img), 5, 3).width(), 5);
    }

    #[test]
    fn svg_part_is_the_same_pixels_as_the_whole_drawing() {
        let path = std::env::temp_dir().join(format!("imgv-test-{}.svg", std::process::id()));
        std::fs::write(&path, r#"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><circle cx="4" cy="4" r="3" fill="red"/></svg>"#).unwrap();
        assert!(is_svg(&path));
        assert_eq!(load(&path).unwrap().width(), 8); // its own size
        let whole = render_svg(&path, [0.0, 0.0, 8.0, 8.0], 10.0).unwrap();
        let part = render_svg(&path, [2.0, 3.0, 4.0, 2.0], 10.0).unwrap();
        assert_eq!((part.width(), part.height()), (40, 20));
        for (x, y, p) in part.enumerate_pixels() {
            assert_eq!(p, whole.get_pixel(x + 20, y + 30));
        }
        assert_eq!(thumbnail(&path, 192).unwrap().width(), 192); // drawn at the thumbnail size
        let _ = std::fs::remove_file(&path);
    }
}
