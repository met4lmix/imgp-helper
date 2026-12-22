//! `imgv mcp`: a Model Context Protocol server over stdio (newline-delimited JSON-RPC 2.0).
//! Every tool works on files; nothing here needs the window.

use crate::imaging;
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

pub const PROTOCOL: &str = "2025-06-18";

fn tools() -> Value {
    let path = json!({"type": "string", "description": "Absolute path of a picture"});
    let out = json!({"type": "string", "description": "Where to write the result (absolute path; its extension picks the format). Omitted: overwrite the input."});
    let quality = json!({"type": "integer", "minimum": 1, "maximum": 100, "description": "JPEG quality, default 90"});
    json!([
        {"name": "open_viewer", "description": "Open a picture in a new IMGV window.",
         "inputSchema": {"type": "object", "properties": {"path": path}, "required": ["path"]}},
        {"name": "image_info", "description": "Size, format, file size, dates and camera details (EXIF) of a picture.",
         "inputSchema": {"type": "object", "properties": {"path": path}, "required": ["path"]}},
        {"name": "list_images", "description": "Pictures IMGV can open directly in a folder, sorted by name (the filmstrip order).",
         "inputSchema": {"type": "object", "properties": {"folder": {"type": "string"}}, "required": ["folder"]}},
        {"name": "histogram", "description": "256-bin red, green, blue and luminance histogram.",
         "inputSchema": {"type": "object", "properties": {"path": path}, "required": ["path"]}},
        {"name": "rotate", "description": "Rotate clockwise by 90, 180 or 270 degrees.",
         "inputSchema": {"type": "object", "properties": {"path": path, "degrees": {"type": "integer", "enum": [90, 180, 270]}, "out": out, "quality": quality}, "required": ["path", "degrees"]}},
        {"name": "resize", "description": "Resize by pixels (width and/or height; the aspect ratio is kept when one is missing) or by percent.",
         "inputSchema": {"type": "object", "properties": {"path": path, "width": {"type": "integer", "minimum": 1}, "height": {"type": "integer", "minimum": 1}, "percent": {"type": "number", "exclusiveMinimum": 0}, "out": {"type": "string"}, "quality": quality}, "required": ["path", "out"]}},
        {"name": "convert", "description": "Save a copy in another format (jpg, png, bmp, tiff, webp, gif, ico, tga, qoi).",
         "inputSchema": {"type": "object", "properties": {"path": path, "out": {"type": "string"}, "quality": quality}, "required": ["path", "out"]}},
        {"name": "thumbnail", "description": "Write a thumbnail no larger than size × size.",
         "inputSchema": {"type": "object", "properties": {"path": path, "size": {"type": "integer", "minimum": 8, "maximum": 4096}, "out": {"type": "string"}}, "required": ["path", "size", "out"]}},
        {"name": "rename", "description": "Rename a picture in its folder (the extension is kept when the new name has none).",
         "inputSchema": {"type": "object", "properties": {"path": path, "new_name": {"type": "string"}}, "required": ["path", "new_name"]}},
        {"name": "delete", "description": "Move a picture to the Recycle Bin / Trash.",
         "inputSchema": {"type": "object", "properties": {"path": path}, "required": ["path"]}},
        {"name": "set_wallpaper", "description": "Set a picture as the desktop background.",
         "inputSchema": {"type": "object", "properties": {"path": path}, "required": ["path"]}},
        {"name": "register_default_viewer", "description": "Register IMGV as an image viewer with the system (Windows then asks the person to confirm in Default apps).",
         "inputSchema": {"type": "object", "properties": {}}}
    ])
}

fn s<'a>(a: &'a Value, k: &str) -> Result<&'a str, String> {
    a.get(k)
        .and_then(|v| v.as_str())
        .ok_or_else(|| format!("missing string argument \"{k}\""))
}

fn file(a: &Value, k: &str) -> Result<PathBuf, String> {
    let p = PathBuf::from(s(a, k)?);
    if !p.is_absolute() {
        return Err(format!("\"{k}\" must be an absolute path"));
    }
    Ok(p)
}

fn u(a: &Value, k: &str) -> Option<u32> {
    a.get(k)
        .and_then(|v| v.as_u64())
        .map(|v| v.min(u32::MAX as u64) as u32)
}

fn out_or_in(a: &Value) -> Result<PathBuf, String> {
    match a.get("out") {
        Some(_) => file(a, "out"),
        None => file(a, "path"),
    }
}

fn quality(a: &Value) -> u8 {
    u(a, "quality").unwrap_or(90).clamp(1, 100) as u8
}

fn written(p: &Path, img: &image::DynamicImage) -> Value {
    json!({"written": p.display().to_string(), "width": img.width(), "height": img.height()})
}

pub fn call(name: &str, a: &Value) -> Result<Value, String> {
    match name {
        "open_viewer" => {
            let p = file(a, "path")?;
            crate::platform::launch_viewer(&p)?;
            Ok(json!({"opened": p.display().to_string()}))
        }
        "image_info" => {
            let p = file(a, "path")?;
            if !p.is_file() {
                return Err("It looks like the file was moved or renamed.".into());
            }
            Ok(serde_json::to_value(imaging::info(&p, None)).unwrap())
        }
        "list_images" => {
            let d = file(a, "folder")?;
            Ok(json!(imaging::list_folder(&d)
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()))
        }
        "histogram" => {
            let h = imaging::histogram(&imaging::load(&file(a, "path")?)?.to_rgba8());
            Ok(
                json!({"red": h[0].to_vec(), "green": h[1].to_vec(), "blue": h[2].to_vec(), "luminance": h[3].to_vec()}),
            )
        }
        "rotate" => {
            let p = file(a, "path")?;
            let q = match u(a, "degrees") {
                Some(90) => 1,
                Some(180) => 2,
                Some(270) => 3,
                _ => return Err("degrees must be 90, 180 or 270".into()),
            };
            if a.get("out").is_none() {
                // in place: lossless for JPEG (EXIF orientation), like the viewer
                imaging::rotate_file(&p, q)?;
                return Ok(written(&p, &imaging::load(&p)?));
            }
            let mut img = imaging::load(&p)?;
            for _ in 0..q {
                img = img.rotate90();
            }
            let o = out_or_in(a)?;
            imaging::save(&img, &o, quality(a))?;
            Ok(written(&o, &img))
        }
        "resize" => {
            let img = imaging::load(&file(a, "path")?)?;
            let (w0, h0) = (img.width() as f64, img.height() as f64);
            let (w, h) = if let Some(pc) = a.get("percent").and_then(|v| v.as_f64()) {
                ((w0 * pc / 100.0).round(), (h0 * pc / 100.0).round())
            } else {
                match (u(a, "width"), u(a, "height")) {
                    (Some(w), Some(h)) => (w as f64, h as f64),
                    (Some(w), None) => (w as f64, (h0 * w as f64 / w0).round()),
                    (None, Some(h)) => ((w0 * h as f64 / h0).round(), h as f64),
                    _ => return Err("give width, height or percent".into()),
                }
            };
            if w < 1.0 || h < 1.0 || w > imaging::MAX_SIDE as f64 || h > imaging::MAX_SIDE as f64 {
                return Err(format!(
                    "Maximum resolution is {0} x {0} pixels.",
                    imaging::MAX_SIDE
                ));
            }
            let img = imaging::resize(&img, w as u32, h as u32);
            let o = file(a, "out")?;
            imaging::save(&img, &o, quality(a))?;
            Ok(written(&o, &img))
        }
        "convert" => {
            let img = imaging::load(&file(a, "path")?)?;
            let o = file(a, "out")?;
            imaging::save(&img, &o, quality(a))?;
            Ok(written(&o, &img))
        }
        "thumbnail" => {
            let size = u(a, "size").unwrap_or(256).clamp(8, 4096);
            let t = image::DynamicImage::ImageRgba8(imaging::thumbnail(&file(a, "path")?, size)?);
            let o = file(a, "out")?;
            imaging::save(&t, &o, 90)?;
            Ok(written(&o, &t))
        }
        "rename" => {
            let p = imaging::rename(&file(a, "path")?, s(a, "new_name")?)?;
            Ok(json!({"path": p.display().to_string()}))
        }
        "delete" => {
            let p = file(a, "path")?;
            if !p.is_file() {
                return Err("It looks like the file was moved or renamed.".into());
            }
            trash::delete(&p).map_err(|e| format!("Sorry, we couldn't delete this item ({e})"))?;
            Ok(json!({"deleted": p.display().to_string()}))
        }
        "set_wallpaper" => {
            let p = file(a, "path")?;
            crate::platform::set_wallpaper(&p)?;
            Ok(json!({"wallpaper": p.display().to_string()}))
        }
        "register_default_viewer" => Ok(json!({"message": crate::platform::register_default()?})),
        _ => Err(format!("unknown tool \"{name}\"")),
    }
}

/// Answer one JSON-RPC message; None for notifications.
pub fn handle(msg: &Value) -> Option<Value> {
    let id = msg.get("id").cloned()?;
    let method = msg.get("method").and_then(|m| m.as_str()).unwrap_or("");
    let result = match method {
        "initialize" => Ok(json!({
            "protocolVersion": msg.pointer("/params/protocolVersion").and_then(|v| v.as_str()).unwrap_or(PROTOCOL),
            "capabilities": {"tools": {"listChanged": false}},
            "serverInfo": {"name": "imgv", "title": "IMGV - Image viewer", "version": env!("CARGO_PKG_VERSION")}
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": tools()})),
        "tools/call" => {
            let name = msg
                .pointer("/params/name")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let args = msg
                .pointer("/params/arguments")
                .cloned()
                .unwrap_or(json!({}));
            Ok(match call(name, &args) {
                Ok(v) => {
                    json!({"content": [{"type": "text", "text": v.to_string()}], "structuredContent": {"result": v}, "isError": false})
                }
                Err(e) => json!({"content": [{"type": "text", "text": e}], "isError": true}),
            })
        }
        _ => Err(json!({"code": -32601, "message": format!("method not found: {method}")})),
    };
    Some(match result {
        Ok(r) => json!({"jsonrpc": "2.0", "id": id, "result": r}),
        Err(e) => json!({"jsonrpc": "2.0", "id": id, "error": e}),
    })
}

pub fn serve() {
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(line.trim_start_matches('\u{feff}')) {
            Ok(msg) => handle(&msg),
            Err(e) => Some(
                json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": e.to_string()}}),
            ),
        };
        if let Some(r) = reply {
            let _ = writeln!(out, "{r}");
            let _ = out.flush();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_round_trip() {
        let init = handle(&json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}})).unwrap();
        assert_eq!(init["result"]["serverInfo"]["name"], "imgv");
        assert!(handle(&json!({"jsonrpc":"2.0","method":"notifications/initialized"})).is_none());
        let list = handle(&json!({"jsonrpc":"2.0","id":2,"method":"tools/list"})).unwrap();
        assert_eq!(list["result"]["tools"].as_array().unwrap().len(), 12);
        let bad = handle(&json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"image_info","arguments":{"path":"relative.png"}}})).unwrap();
        assert_eq!(bad["result"]["isError"], true);
    }

    #[test]
    fn tools_write_files() {
        let dir = std::env::temp_dir().join(format!("imgv-mcp-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("a.png");
        image::RgbaImage::from_pixel(40, 20, image::Rgba([200, 30, 30, 255]))
            .save(&src)
            .unwrap();
        let p = |n: &str| dir.join(n).display().to_string();
        let r = call(
            "rotate",
            &json!({"path": p("a.png"), "degrees": 90, "out": p("r.png")}),
        )
        .unwrap();
        assert_eq!(
            (r["width"].as_u64(), r["height"].as_u64()),
            (Some(20), Some(40))
        );
        let r = call(
            "resize",
            &json!({"path": p("a.png"), "percent": 50, "out": p("s.jpg")}),
        )
        .unwrap();
        assert_eq!(r["width"], 20);
        let r = call("convert", &json!({"path": p("a.png"), "out": p("e.bmp")})).unwrap();
        assert_eq!(r["width"], 40);
        assert!(call(
            "resize",
            &json!({"path": p("a.png"), "width": 99999, "out": p("c.png")})
        )
        .is_err());
        assert!(call("edit", &json!({"path": p("a.png")})).is_err());
        assert_eq!(
            call("list_images", &json!({"folder": dir.display().to_string()}))
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            4
        ); // a, r, s, e (the refused resize wrote nothing)
        let _ = std::fs::remove_dir_all(&dir);
    }
}
