//! What talks to the operating system: default-viewer registration, wallpaper, print,
//! "Open with", "Show in folder" and starting a second IMGV.

use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg_attr(any(windows, target_os = "macos"), allow(dead_code))]
pub const MIME_TYPES: &[&str] = &[
    "image/jpeg",
    "image/png",
    "image/gif",
    "image/bmp",
    "image/x-bmp",
    "image/tiff",
    "image/webp",
    "image/x-icon",
    "image/vnd.microsoft.icon",
    "image/x-tga",
    "image/x-portable-anymap",
    "image/x-portable-bitmap",
    "image/x-portable-graymap",
    "image/x-portable-pixmap",
    "image/vnd.radiance",
    "image/x-exr",
    "image/qoi",
    "image/svg+xml",
    "image/x-dds",
];

fn exe() -> PathBuf {
    std::env::current_exe().unwrap_or_else(|_| PathBuf::from("imgv"))
}

/// Start another IMGV window on `path` without waiting for it.
pub fn launch_viewer(path: &Path) -> Result<(), String> {
    Command::new(exe())
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

fn run(cmd: &mut Command) -> Result<(), String> {
    let out = cmd
        .output()
        .map_err(|e| format!("{:?}: {e}", cmd.get_program()))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

#[cfg(windows)]
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

// ------------------------------------------------------------- default viewer

#[cfg(windows)]
const PNG_ICON: &[u8] = include_bytes!("../assets/png.ico");
#[cfg(windows)]
const SVG_ICON: &[u8] = include_bytes!("../assets/svg.ico");
#[cfg(windows)]
const WEBP_ICON: &[u8] = include_bytes!("../assets/webp.ico");

/// The file type IMGV registers an extension under: .svg and .webp have their own icons, every other
/// picture (jpg, bmp, gif, …) shows the PNG icon (person's request 2026-12-07).
#[cfg(windows)]
fn prog_id(ext: &str) -> &'static str {
    match ext {
        "png" => "IMGV.png",
        "svg" => "IMGV.svg",
        "webp" => "IMGV.webp",
        _ => "IMGV.Image",
    }
}

/// Explorer reads a file type's icon from a file, so it goes beside the exe (`imgv-png.ico`).
#[cfg(windows)]
fn write_icon(name: &str, bytes: &[u8]) -> Result<String, String> {
    let path = exe().with_file_name(format!("imgv-{name}.ico"));
    if std::fs::read(&path).ok().as_deref() != Some(bytes) {
        std::fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(path.display().to_string())
}

#[cfg(windows)]
pub fn register_default() -> Result<String, String> {
    let exe = exe().display().to_string();
    let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let mut reg = String::from("Windows Registry Editor Version 5.00\r\n\r\n");
    let classes = "HKEY_CURRENT_USER\\Software\\Classes";
    // .svg and .webp show their own file icons, every other picture the PNG one (written beside the exe);
    // Explorer shows them only until a thumbnail is ready
    let png = write_icon("png", PNG_ICON)?;
    for (id, name, icon) in [
        ("IMGV.Image", "IMGV image", png.clone()),
        ("IMGV.png", "PNG image", png),
        ("IMGV.svg", "SVG image", write_icon("svg", SVG_ICON)?),
        ("IMGV.webp", "WebP image", write_icon("webp", WEBP_ICON)?),
    ] {
        reg += &format!("[{classes}\\{id}]\r\n@=\"{name}\"\r\n\r\n");
        reg += &format!(
            // "path,0" WITHOUT quotes: Windows' icon lookup fails on a quoted path (found 2026-12-07)
            "[{classes}\\{id}\\DefaultIcon]\r\n@=\"{},0\"\r\n\r\n",
            esc(&icon)
        );
        reg += &format!(
            "[{classes}\\{id}\\shell\\open\\command]\r\n@=\"\\\"{}\\\" \\\"%1\\\"\"\r\n\r\n",
            esc(&exe)
        );
    }
    reg += "[HKEY_CURRENT_USER\\Software\\IMGV\\Capabilities]\r\n\"ApplicationName\"=\"IMGV\"\r\n\"ApplicationDescription\"=\"IMGV - Image viewer\"\r\n\r\n";
    reg += "[HKEY_CURRENT_USER\\Software\\IMGV\\Capabilities\\FileAssociations]\r\n";
    for e in crate::imaging::EXTENSIONS {
        reg += &format!("\".{e}\"=\"{}\"\r\n", prog_id(e));
    }
    reg += "\r\n[HKEY_CURRENT_USER\\Software\\RegisteredApplications]\r\n\"IMGV\"=\"Software\\\\IMGV\\\\Capabilities\"\r\n\r\n";
    for e in crate::imaging::EXTENSIONS {
        reg += &format!("[{classes}\\.{e}\\OpenWithProgids]\r\n\"{}\"=hex(0):\r\n\r\n", prog_id(e));
    }
    import_reg(&reg)?;
    notify_assoc();
    // Windows lets only the person pick the default: open IMGV's page in Default apps.
    let _ = Command::new("cmd")
        .args([
            "/c",
            "start",
            "",
            "ms-settings:defaultapps?registeredAppUser=IMGV",
        ])
        .spawn();
    Ok("IMGV is registered for pictures. In the Default apps page that opened, choose IMGV for the file types you want.".into())
}

#[cfg(windows)]
pub fn unregister_default() -> Result<String, String> {
    let classes = "HKEY_CURRENT_USER\\Software\\Classes";
    let mut reg = format!("Windows Registry Editor Version 5.00\r\n\r\n[-{classes}\\IMGV.Image]\r\n\r\n[-{classes}\\IMGV.png]\r\n\r\n[-{classes}\\IMGV.svg]\r\n\r\n[-{classes}\\IMGV.webp]\r\n\r\n[-HKEY_CURRENT_USER\\Software\\IMGV]\r\n\r\n");
    reg += "[HKEY_CURRENT_USER\\Software\\RegisteredApplications]\r\n\"IMGV\"=-\r\n\r\n";
    for e in crate::imaging::EXTENSIONS {
        reg += &format!("[{classes}\\.{e}\\OpenWithProgids]\r\n\"{}\"=-\r\n\r\n", prog_id(e));
    }
    import_reg(&reg)?;
    notify_assoc();
    Ok("IMGV is no longer registered for pictures.".into())
}

#[cfg(windows)]
fn import_reg(text: &str) -> Result<(), String> {
    let path = std::env::temp_dir().join(format!("imgv-{}.reg", std::process::id()));
    let mut bytes = vec![0xFF, 0xFE];
    for u in text.encode_utf16() {
        bytes.extend_from_slice(&u.to_le_bytes());
    }
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    let r = run(Command::new("reg").arg("import").arg(&path));
    let _ = std::fs::remove_file(&path);
    r
}

#[cfg(windows)]
fn notify_assoc() {
    use windows_sys::Win32::UI::Shell::{SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};
    unsafe {
        SHChangeNotify(
            SHCNE_ASSOCCHANGED as i32,
            SHCNF_IDLIST,
            std::ptr::null(),
            std::ptr::null(),
        )
    };
}

#[cfg(all(unix, not(target_os = "macos")))]
fn desktop_file() -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/share")
        });
    base.join("applications/imgv.desktop")
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn register_default() -> Result<String, String> {
    let f = desktop_file();
    std::fs::create_dir_all(f.parent().unwrap()).map_err(|e| e.to_string())?;
    let text = format!(
        "[Desktop Entry]\nType=Application\nName=IMGV\nGenericName=Image viewer\nComment=View and edit pictures\nExec=\"{}\" %F\nIcon=image-viewer\nTerminal=false\nCategories=Graphics;Viewer;\nMimeType={};\n",
        exe().display(),
        MIME_TYPES.join(";")
    );
    std::fs::write(&f, text).map_err(|e| e.to_string())?;
    let _ = Command::new("update-desktop-database")
        .arg(f.parent().unwrap())
        .output();
    run(Command::new("xdg-mime")
        .arg("default")
        .arg("imgv.desktop")
        .args(MIME_TYPES))?;
    Ok(format!(
        "IMGV is now the default image viewer ({}).",
        f.display()
    ))
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn unregister_default() -> Result<String, String> {
    let f = desktop_file();
    let _ = std::fs::remove_file(&f);
    let _ = Command::new("update-desktop-database")
        .arg(f.parent().unwrap())
        .output();
    Ok("IMGV's desktop entry was removed.".into())
}

#[cfg(target_os = "macos")]
pub fn register_default() -> Result<String, String> {
    let exe = exe();
    let app = exe
        .ancestors()
        .find(|p| p.extension().map(|e| e == "app").unwrap_or(false))
        .map(|p| p.to_path_buf());
    let Some(app) = app else {
        return Err(
            "Run IMGV from IMGV.app (see packaging/macos) to register it as the default viewer."
                .into(),
        );
    };
    let ls = "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister";
    let _ = Command::new(ls).arg("-f").arg(&app).output();
    let utis = [
        "public.jpeg",
        "public.png",
        "com.compuserve.gif",
        "com.microsoft.bmp",
        "public.tiff",
        "org.webmproject.webp",
        "public.svg-image",
        "com.microsoft.ico",
    ];
    if Command::new("duti").arg("-h").output().is_ok() {
        for u in utis {
            let _ = Command::new("duti")
                .args(["-s", "dev.imgv.viewer", u, "viewer"])
                .output();
        }
        Ok("IMGV is now the default image viewer.".into())
    } else {
        Ok("IMGV.app is registered. To make it the default: Finder ▸ select a picture ▸ Get Info ▸ Open with ▸ IMGV ▸ Change All.".into())
    }
}

#[cfg(target_os = "macos")]
pub fn unregister_default() -> Result<String, String> {
    Ok("On macOS choose another app in Finder ▸ Get Info ▸ Open with ▸ Change All.".into())
}

// ------------------------------------------------------------- wallpaper

/// Formats every desktop accepts; others are converted to PNG first.
fn wallpaper_file(path: &Path) -> Result<PathBuf, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ["jpg", "jpeg", "png", "bmp"].contains(&ext.as_str()) {
        return Ok(std::fs::canonicalize(path).map_err(|e| e.to_string())?);
    }
    let img = crate::imaging::load(path)?;
    let out = crate::config::data_dir().join("wallpaper.png");
    std::fs::create_dir_all(out.parent().unwrap()).map_err(|e| e.to_string())?;
    crate::imaging::save(&img, &out, 95)?;
    Ok(out)
}

#[cfg(windows)]
pub fn set_wallpaper(path: &Path) -> Result<(), String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SPI_SETDESKWALLPAPER,
    };
    let f = wallpaper_file(path)?;
    let s = f.display().to_string();
    let s = s.strip_prefix(r"\\?\").unwrap_or(&s).to_string();
    let mut w = wide(&s);
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            w.as_mut_ptr() as _,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    };
    if ok != 0 {
        Ok(())
    } else {
        Err("We can't set this one as your background.".into())
    }
}

#[cfg(target_os = "macos")]
pub fn set_wallpaper(path: &Path) -> Result<(), String> {
    let f = wallpaper_file(path)?;
    let script = format!(
        "tell application \"System Events\" to tell every desktop to set picture to \"{}\"",
        f.display().to_string().replace('"', "\\\"")
    );
    run(Command::new("osascript").arg("-e").arg(script))
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn set_wallpaper(path: &Path) -> Result<(), String> {
    let f = wallpaper_file(path)?;
    let uri = format!("file://{}", f.display());
    let gnome = run(Command::new("gsettings").args([
        "set",
        "org.gnome.desktop.background",
        "picture-uri",
        &uri,
    ]));
    let _ = Command::new("gsettings")
        .args([
            "set",
            "org.gnome.desktop.background",
            "picture-uri-dark",
            &uri,
        ])
        .output();
    gnome
        .or_else(|_| run(Command::new("plasma-apply-wallpaperimage").arg(&f)))
        .or_else(|_| {
            run(Command::new("xfconf-query")
                .args([
                    "-c",
                    "xfce4-desktop",
                    "-p",
                    "/backdrop/screen0/monitor0/workspace0/last-image",
                    "-s",
                ])
                .arg(&f))
        })
        .or_else(|_| run(Command::new("feh").arg("--bg-fill").arg(&f)))
        .map_err(|_| "We can't set this one as your background.".to_string())
}

// ------------------------------------------------------------- print, open with, folder

#[cfg(windows)]
pub fn print(path: &Path) -> Result<(), String> {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let file = wide(&path.display().to_string());
    let verb = wide("print");
    let r = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if r as isize > 32 {
        Ok(())
    } else {
        // no "print" verb for this type: Paint prints with its own dialog
        Command::new("mspaint")
            .arg("/p")
            .arg(path)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

#[cfg(not(windows))]
pub fn print(path: &Path) -> Result<(), String> {
    run(Command::new("lp").arg(path)).map_err(|e| format!("Printing failed: {e}"))
}

#[cfg(windows)]
pub fn open_with(path: &Path) -> Result<(), String> {
    Command::new("rundll32.exe")
        .arg("shell32.dll,OpenAs_RunDLL")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(target_os = "macos")]
pub fn open_with(path: &Path) -> Result<(), String> {
    // macOS has no stand-alone chooser: reveal it so "Open With" is one right-click away
    show_in_folder(path)
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn open_with(path: &Path) -> Result<(), String> {
    show_in_folder(path)
}

#[cfg(windows)]
pub fn show_in_folder(path: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    Command::new("explorer.exe")
        .raw_arg(format!("/select,\"{}\"", path.display()))
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(target_os = "macos")]
pub fn show_in_folder(path: &Path) -> Result<(), String> {
    Command::new("open")
        .arg("-R")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn show_in_folder(path: &Path) -> Result<(), String> {
    let dir = path.parent().unwrap_or(Path::new("."));
    Command::new("xdg-open")
        .arg(dir)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}
