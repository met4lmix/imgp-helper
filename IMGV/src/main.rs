#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
//! IMGV - Image viewer.
//!
//! imgv [picture|folder]          open the viewer
//! imgv mcp                       MCP server on stdin/stdout
//! imgv --register / --unregister default image viewer
//! imgv --portable                keep settings beside the program (also: a file named `portable`)
//! imgv --screenshot out.png      draw ~120 frames, save the window picture, exit
//! imgv --live <picture>           also take pictures on stdin, report the shown one on stdout (live preview)

mod config;
mod icons;
mod imaging;
mod mcp;
mod platform;
mod ui;

use std::path::PathBuf;

fn console_print(msg: &str) {
    // a GUI-subsystem exe has no console; attach to the parent's so CLI answers are visible
    #[cfg(windows)]
    unsafe {
        windows_sys::Win32::System::Console::AttachConsole(
            windows_sys::Win32::System::Console::ATTACH_PARENT_PROCESS,
        );
    }
    println!("{msg}");
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args
        .first()
        .map(|a| a == "mcp" || a == "--mcp")
        .unwrap_or(false)
    {
        mcp::serve();
        return;
    }
    if let Some(i) = args.iter().position(|a| a == "--portable") {
        args.remove(i);
        config::set_portable_flag(true);
    }
    for (flag, f) in [
        (
            "--register",
            platform::register_default as fn() -> Result<String, String>,
        ),
        ("--unregister", platform::unregister_default),
    ] {
        if args.iter().any(|a| a == flag) {
            match f() {
                Ok(m) => console_print(&m),
                Err(e) => {
                    console_print(&format!("IMGV: {e}"));
                    std::process::exit(1);
                }
            }
            return;
        }
    }
    if args.iter().any(|a| a == "--help" || a == "-h" || a == "/?") {
        console_print("IMGV - Image viewer\n  imgv [picture|folder]\n  imgv mcp\n  imgv --register | --unregister\n  imgv --portable\n  imgv --screenshot <file.png> [picture]");
        return;
    }
    let live = match args.iter().position(|a| a == "--live") {
        Some(i) => {
            args.remove(i);
            true
        }
        None => false,
    };
    let mut screenshot = None;
    if let Some(i) = args.iter().position(|a| a == "--screenshot") {
        args.remove(i);
        if i < args.len() {
            screenshot = Some(PathBuf::from(args.remove(i)));
        }
    }
    let target = args
        .into_iter()
        .find(|a| !a.starts_with("--"))
        .map(PathBuf::from);
    if let Err(e) = ui::run(target, screenshot, live) {
        console_print(&format!("IMGV: {e}"));
        std::process::exit(1);
    }
}
