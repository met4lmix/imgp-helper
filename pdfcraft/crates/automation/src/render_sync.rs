//! `page_render_sync` (fork change): the document's own background render pool — the one the
//! desktop canvas uses, with its worker threads, shared parse, per-worker caches, tiles and
//! cancellation — driven by polling over a sequential tool interface.
//!
//! Each call replaces the pool's demand list with `requests` (most urgent first: work still
//! wanted is kept, obsolete renders are cancelled, an empty list cancels everything) and returns
//! the renders that have finished, each written as raw premultiplied BGRA8 to a new file. A result
//! is delivered once, and only while its request is still listed, so a client resends its whole
//! outstanding demand on every call and drops what it has received. The engine replaces the pool
//! on edits, undo, redo and saves, which drops queued work: `generation` tells the client.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use pdfcraft_render::{RenderRequest, RenderedPage, RequestKind, Tile};
use serde_json::{Map, Value, json};

use crate::{Args, Automation, Result, ToolError, failed};

/// Most requests one call may list.
pub(crate) const MAX_REQUESTS: usize = 512;
/// Largest scale (device pixels per point): the renderer's own limit for tiles.
const MAX_SCALE: f64 = 400.0;
/// Largest tile side in device pixels: the renderer's limit.
const MAX_TILE_SIDE: i64 = 4096;
/// Largest tile origin. The renderer offsets tiles in f32, which holds integers exactly up to
/// 2^24, so a tile stays byte-equal to the matching crop of a whole-page render.
const MAX_TILE_ORIGIN: i64 = 1 << 24;
/// Largest tag: the integers a JSON client represents exactly (2^53 - 1).
const MAX_TAG: u64 = (1 << 53) - 1;
/// Longest wait for the first result.
const MAX_WAIT_MS: i64 = 100;
/// One call stops delivering once it has delivered this many results or pixel bytes.
const MAX_RESULTS: usize = 16;
const MAX_BYTES: u64 = 64 * 1024 * 1024;
/// File names tried before giving up when earlier ones already exist (left by another process).
const NAME_ATTEMPTS: usize = 1024;

/// Names result files `<n>.bgra`, unique for the life of the process.
static NEXT_FILE: AtomicU64 = AtomicU64::new(1);

fn bad(m: impl Into<String>) -> ToolError {
    ToolError::InvalidArgs(m.into())
}

/// A request and its scale exactly as the client sent it (echoed back, so it can match results).
struct Wanted {
    req: RenderRequest,
    scale: f64,
}

impl Automation {
    pub(crate) fn page_render_sync(&self, a: &Args) -> Result<Value> {
        let doc = self.doc(a)?;
        let folder = self.resolve(a.str("folder")?, true)?;
        let folder = std::path::absolute(&folder).map_err(|e| failed(format!("{}: {e}", folder.display())))?;
        let rows = a.get("requests").and_then(Value::as_array).ok_or_else(|| bad("requests must be an array of {page, scale, tile, tag}"))?;
        if rows.len() > MAX_REQUESTS {
            return Err(bad(format!("requests may list at most {MAX_REQUESTS} renders, not {}", rows.len())));
        }
        let pages = doc.info.pages.len();
        let wanted = rows.iter().enumerate().map(|(i, row)| parse_request(i, row, pages)).collect::<Result<Vec<_>>>()?;
        let wait_ms = a.opt_int("wait_ms")?.unwrap_or(0);
        if !(0..=MAX_WAIT_MS).contains(&wait_ms) {
            return Err(bad(format!("wait_ms must be from 0 to {MAX_WAIT_MS}")));
        }
        std::fs::create_dir_all(&folder).map_err(|e| failed(format!("{}: {e}", folder.display())))?;

        doc.renderer.set_queue(wanted.iter().map(|w| w.req).collect());
        let deadline = Instant::now() + Duration::from_millis(u64::try_from(wait_ms).unwrap_or(0));
        let mut results = Vec::new();
        let mut bytes = 0u64;
        while results.len() < MAX_RESULTS && bytes < MAX_BYTES {
            let Some(out) = doc.renderer.try_recv() else {
                if results.is_empty() && Instant::now() < deadline {
                    std::thread::sleep(Duration::from_millis(1));
                    continue;
                }
                break;
            };
            bytes = bytes.saturating_add(u64::try_from(out.rgba.len()).unwrap_or(u64::MAX));
            results.push(deliver(&folder, &wanted, out));
        }
        Ok(json!({ "generation": doc.edit_generation(), "results": results }))
    }
}

fn parse_request(i: usize, row: &Value, pages: usize) -> Result<Wanted> {
    let at = |what: String| bad(format!("requests[{i}]: {what}"));
    let row = row.as_object().ok_or_else(|| at("must be an object with page, scale and optional tile and tag".into()))?;
    if let Some(k) = row.keys().find(|k| !matches!(k.as_str(), "page" | "scale" | "tile" | "tag")) {
        return Err(at(format!("unknown key {k:?} (expected: page, scale, tile, tag)")));
    }
    let page = row
        .get("page")
        .and_then(Value::as_u64)
        .and_then(|p| usize::try_from(p).ok())
        .filter(|p| (1..=pages).contains(p))
        .ok_or_else(|| at(format!("page must be an integer from 1 to {pages}")))?;
    // `as f32` saturates; a positive value too small for f32 becomes 0 and is refused.
    let scale = row
        .get("scale")
        .and_then(Value::as_f64)
        .filter(|s| s.is_finite() && *s > 0.0 && *s <= MAX_SCALE && (*s as f32) > 0.0)
        .ok_or_else(|| at(format!("scale must be a number above 0 and at most {MAX_SCALE}")))?;
    let tile = match row.get("tile").filter(|t| !t.is_null()) {
        None => None,
        Some(t) => Some(parse_tile(t).ok_or_else(|| {
            at(format!("tile must be [x, y, w, h]: integers, x and y from 0 to {MAX_TILE_ORIGIN}, w and h from 1 to {MAX_TILE_SIDE}"))
        })?),
    };
    let tag = match row.get("tag").filter(|t| !t.is_null()) {
        None => 0,
        Some(t) => t.as_u64().filter(|t| *t <= MAX_TAG).ok_or_else(|| at("tag must be an integer from 0 to 2^53 - 1".into()))?,
    };
    // preview: false = full fidelity (a preview render skips tiny images).
    let req = RenderRequest { page: page - 1, kind: RequestKind::Pixels, tile, scale: scale as f32, tag, preview: false };
    Ok(Wanted { req, scale })
}

fn parse_tile(v: &Value) -> Option<Tile> {
    let a = v.as_array().filter(|a| a.len() == 4)?;
    let n = |i: usize| a.get(i).and_then(Value::as_i64);
    let (x, y, w, h) = (n(0)?, n(1)?, n(2)?, n(3)?);
    let (origin, side) = (0..=MAX_TILE_ORIGIN, 1..=MAX_TILE_SIDE);
    if !(origin.contains(&x) && origin.contains(&y) && side.contains(&w) && side.contains(&h)) {
        return None;
    }
    Some(Tile { x: u32::try_from(x).ok()?, y: u32::try_from(y).ok()?, w: u32::try_from(w).ok()?, h: u32::try_from(h).ok()? })
}

/// One result row; its pixels go to a new file unless the render failed.
fn deliver(folder: &Path, wanted: &[Wanted], out: RenderedPage) -> Value {
    let r = out.request;
    let scale = wanted.iter().find(|w| w.req == r).map_or(f64::from(r.scale), |w| w.scale);
    let mut row = Map::new();
    row.insert("page".into(), json!(r.page.saturating_add(1)));
    row.insert("scale".into(), json!(scale));
    row.insert("tile".into(), r.tile.map_or(Value::Null, |t| json!([t.x, t.y, t.w, t.h])));
    row.insert("tag".into(), json!(r.tag));
    row.insert("width".into(), json!(out.width));
    row.insert("height".into(), json!(out.height));
    row.insert("millis".into(), json!(out.millis));
    let written = match &out.error {
        Some(e) => Err(e.clone()),
        None => write_bgra(folder, &out),
    };
    match written {
        Ok(path) => {
            row.insert("file".into(), json!(path.to_string_lossy()));
        }
        Err(e) => {
            row.insert("file".into(), Value::Null);
            row.insert("error".into(), json!(e));
        }
    }
    Value::Object(row)
}

/// Write `out` as premultiplied BGRA8 (its RGBA with R and B swapped) to a new `<n>.bgra`.
fn write_bgra(folder: &Path, out: &RenderedPage) -> std::result::Result<PathBuf, String> {
    let expected = u64::from(out.width).saturating_mul(u64::from(out.height)).saturating_mul(4);
    if u64::try_from(out.rgba.len()).ok() != Some(expected) {
        return Err(format!("the renderer returned {} bytes for {}×{} pixels", out.rgba.len(), out.width, out.height));
    }
    let mut bgra = out.rgba.to_vec();
    for px in bgra.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
    }
    for _ in 0..NAME_ATTEMPTS {
        let path = folder.join(format!("{}.bgra", NEXT_FILE.fetch_add(1, Ordering::Relaxed)));
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut f) => {
                return match f.write_all(&bgra) {
                    Ok(()) => Ok(path),
                    Err(e) => {
                        drop(f);
                        let _ = std::fs::remove_file(&path);
                        Err(format!("{}: {e}", path.display()))
                    }
                };
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("{}: {e}", path.display())),
        }
    }
    Err(format!("{}: no free file name", folder.display()))
}
