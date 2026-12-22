//! `page_render_sync` (fork change): background renders of whole pages and tiles delivered as raw
//! BGRA files, and hostile arguments refused without a panic.

use std::path::{Path, PathBuf};

use pdfcraft_automation::{Automation, Content, ToolError};
use serde_json::{Value, json};

/// A PDF with one 200×300 pt page: a red box, a blue diagonal line and some text.
fn fixture() -> Vec<u8> {
    let body = "1 0 0 rg 20 20 60 40 re f 0 0 1 RG 3 w 10 290 m 190 10 l S BT 0 g /F1 24 Tf 20 150 Td (Page 1) Tj ET";
    let objs = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [4 0 R] /Count 1 /MediaBox [0 0 200 300] >>".into(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".into(),
        "<< /Type /Page /Parent 2 0 R /Contents 5 0 R /Resources << /Font << /F1 3 0 R >> >> >>".into(),
        format!("<< /Length {} >>\nstream\n{body}\nendstream", body.len()),
    ];
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (i, o) in objs.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n{o}\nendobj\n", i + 1).as_bytes());
    }
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for o in offsets {
        out.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1).as_bytes());
    out
}

/// A fresh root with `a.pdf` open; returns the root, the automation and the document id.
fn open(test: &str) -> (PathBuf, Automation, u64) {
    let dir = std::env::temp_dir().join(format!("pdfcraft-render-sync-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.pdf"), fixture()).unwrap();
    let mut a = Automation::new().with_root(&dir).unwrap();
    let doc = json_of(a.call("doc_open", &json!({ "path": "a.pdf" })).unwrap())["doc"].as_u64().unwrap();
    (dir, a, doc)
}

fn json_of(mut c: Vec<Content>) -> Value {
    match c.remove(0) {
        Content::Json(v) => v,
        other => panic!("expected JSON, got {other:?}"),
    }
}

fn sync(a: &mut Automation, args: Value) -> Value {
    json_of(a.call("page_render_sync", &args).unwrap_or_else(|e| panic!("page_render_sync {args}: {e}")))
}

/// Poll until every request (each with a distinct tag) has a result; returns them by tag order.
fn collect(a: &mut Automation, doc: u64, requests: Value) -> (Vec<Value>, u64) {
    let mut pending = requests.as_array().unwrap().clone();
    let mut got = Vec::new();
    for _ in 0..600 {
        let reply = sync(a, json!({ "doc": doc, "folder": "out", "requests": pending, "wait_ms": 50 }));
        let generation = reply["generation"].as_u64().unwrap();
        for r in reply["results"].as_array().unwrap() {
            assert!(r.get("error").is_none(), "render failed: {r}");
            pending.retain(|p| p["tag"] != r["tag"]);
            got.push(r.clone());
        }
        if pending.is_empty() {
            got.sort_by_key(|r| r["tag"].as_u64());
            return (got, generation);
        }
    }
    panic!("{} render(s) never arrived", pending.len());
}

/// The file of a result, checked to hold exactly width × height × 4 bytes.
fn pixels(root: &Path, r: &Value) -> (usize, usize, Vec<u8>) {
    let (w, h) = (r["width"].as_u64().unwrap() as usize, r["height"].as_u64().unwrap() as usize);
    let file = PathBuf::from(r["file"].as_str().unwrap());
    assert!(file.starts_with(root.canonicalize().unwrap()), "{} is outside the root", file.display());
    assert_eq!(file.extension().and_then(|e| e.to_str()), Some("bgra"));
    let bytes = std::fs::read(&file).unwrap();
    assert_eq!(bytes.len(), w * h * 4, "{r}");
    (w, h, bytes)
}

#[test]
fn whole_pages_and_tiles_arrive_as_bgra_files() {
    let (root, mut a, doc) = open("tiles");
    let tiles = [[30, 40, 50, 30], [32, 470, 100, 100], [256, 300, 144, 300], [0, 0, 400, 600]];
    let mut requests = vec![json!({ "page": 1, "scale": 2.0, "tag": 0 })];
    for (i, t) in tiles.iter().enumerate() {
        requests.push(json!({ "page": 1, "scale": 2.0, "tile": t, "tag": i + 1 }));
    }
    let (results, _) = collect(&mut a, doc, Value::Array(requests));

    let whole = &results[0];
    assert_eq!((whole["page"].as_u64(), whole["scale"].as_f64(), whole["tile"].is_null()), (Some(1), Some(2.0), true));
    let (w, h, page) = pixels(&root, whole);
    assert_eq!((w, h), (400, 600));
    // BGRA: inside the red box (20..80 × 240..280 pt from the top) and on white paper.
    let at = |x: usize, y: usize| &page[(y * w + x) * 4..][..4];
    let red = at(100, 520);
    assert!(red[0] < 30 && red[1] < 30 && red[2] > 225 && red[3] == 255, "the red box in BGRA: {red:?}");
    assert_eq!(at(390, 300), [255u8, 255, 255, 255], "paper");

    for (r, t) in results[1..].iter().zip(tiles) {
        assert_eq!(r["tile"], json!(t));
        let (tw, th, tile) = pixels(&root, r);
        assert_eq!((tw, th), (t[2], t[3]));
        for row in 0..th {
            let from = ((t[1] + row) * w + t[0]) * 4;
            assert!(tile[row * tw * 4..][..tw * 4] == page[from..][..tw * 4], "tile {t:?} differs from the page at row {row}");
        }
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn an_edit_moves_the_generation_and_rendering_goes_on() {
    let (root, mut a, doc) = open("edit");
    let (_, before) = collect(&mut a, doc, json!([{ "page": 1, "scale": 0.5, "tag": 7 }]));
    json_of(a.call("page_rotate", &json!({ "doc": doc, "degrees": 90 })).unwrap());
    let (after, generation) = collect(&mut a, doc, json!([{ "page": 1, "scale": 0.5, "tag": 7 }]));
    assert_ne!(before, generation);
    assert_eq!((after[0]["width"].as_u64(), after[0]["height"].as_u64()), (Some(150), Some(100)), "the rotated page");
    // An empty list cancels everything and delivers nothing.
    assert_eq!(sync(&mut a, json!({ "doc": doc, "folder": "out", "requests": [] }))["results"], json!([]));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn hostile_requests_are_refused() {
    let (root, mut a, doc) = open("hostile");
    let request = |r: Value| json!({ "doc": doc, "folder": "out", "requests": [r] });
    let many: Vec<Value> = (0..10_000).map(|i| json!({ "page": 1, "scale": 1.0, "tag": i })).collect();
    let file = root.join("a.pdf").to_string_lossy().into_owned();
    let cases = [
        request(json!({ "page": 1, "scale": 0 })),
        request(json!({ "page": 1, "scale": -1 })),
        request(json!({ "page": 1, "scale": 1e9 })),
        request(json!({ "page": 1, "scale": 1e-60 })),
        request(json!({ "page": 1, "scale": "2" })),
        request(json!({ "page": 1, "scale": null })),
        request(json!({ "page": 1 })),
        request(json!({ "page": 0, "scale": 1 })),
        request(json!({ "page": 2, "scale": 1 })),
        request(json!({ "page": -1, "scale": 1 })),
        request(json!({ "page": 1.5, "scale": 1 })),
        request(json!({ "page": u64::MAX, "scale": 1 })),
        request(json!({ "page": 1, "scale": 1, "tile": [-1, 0, 10, 10] })),
        request(json!({ "page": 1, "scale": 1, "tile": [0, 0, 0, 10] })),
        request(json!({ "page": 1, "scale": 1, "tile": [0, 0, 4097, 10] })),
        request(json!({ "page": 1, "scale": 1, "tile": [i64::MAX, 0, 10, 10] })),
        request(json!({ "page": 1, "scale": 1, "tile": [0, 0, 10] })),
        request(json!({ "page": 1, "scale": 1, "tile": [0, 0, 10, 10, 10] })),
        request(json!({ "page": 1, "scale": 1, "tile": [0.5, 0, 10, 10] })),
        request(json!({ "page": 1, "scale": 1, "tile": "0,0,10,10" })),
        request(json!({ "page": 1, "scale": 1, "tag": -1 })),
        request(json!({ "page": 1, "scale": 1, "tag": u64::MAX })),
        request(json!({ "page": 1, "scale": 1, "dpi": 96 })),
        request(json!({ "page": 1, "scale": 1, "tile": { "x": 0 } })),
        request(json!([1, 1.0])),
        request(json!(null)),
        json!({ "doc": doc, "folder": "out", "requests": many }),
        json!({ "doc": doc, "folder": "out", "requests": {} }),
        json!({ "doc": doc, "folder": "out", "requests": [], "wait_ms": 101 }),
        json!({ "doc": doc, "folder": "out", "requests": [], "wait_ms": -1 }),
        json!({ "doc": doc, "folder": "../outside", "requests": [] }),
        json!({ "doc": doc, "folder": file, "requests": [] }),
        json!({ "doc": doc, "folder": "a.pdf", "requests": [] }),
        json!({ "doc": 99, "folder": "out", "requests": [] }),
    ];
    for args in cases {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| a.call("page_render_sync", &args))) {
            Ok(Err(ToolError::InvalidArgs(_) | ToolError::Failed(_))) => {}
            Ok(other) => panic!("{args} was not refused: {other:?}"),
            Err(_) => panic!("{args} panicked"),
        }
    }
    assert!(!root.parent().unwrap().join("outside").exists(), "a folder was created outside the root");
    let _ = std::fs::remove_dir_all(&root);
}
