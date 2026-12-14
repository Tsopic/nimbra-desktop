//! Embeds the translations (`locales/<id>/**/*.ftl`, read by `src/i18n.rs`), and on
//! Windows gives nimbra.exe its icon and version details (what Explorer, the taskbar and
//! Settings > Apps show).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn main() {
    embed_locales();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rerun-if-changed=macos/NotificationPanel.m");
        cc::Build::new()
            .file("macos/NotificationPanel.m")
            .flag("-fobjc-arc")
            .compile("nimbra_notification_panel");
        println!("cargo:rustc-link-lib=framework=AppKit");
        println!("cargo:rustc-link-lib=framework=CoreGraphics");
        println!("cargo:rustc-link-lib=framework=QuartzCore");
    }
    println!("cargo:rerun-if-changed=assets/windows/nimbra.ico");
    // Building for Windows on Windows only: the resource compiler is the Windows SDK's. A
    // check from a Mac (`cargo xwin clippy`) needs no icon.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") || !cfg!(windows) {
        return;
    }
    let mut resource = winresource::WindowsResource::new();
    resource
        .set_icon("assets/windows/nimbra.ico")
        .set("ProductName", "Nimbra")
        .set("FileDescription", "Nimbra")
        .set("InternalName", "nimbra")
        .set("OriginalFilename", "nimbra.exe");
    if let Err(error) = resource.compile() {
        // A build without the SDK's tools still makes a working exe, with the default icon.
        println!("cargo:warning=no icon in nimbra.exe: {error}");
    }
}

/// Writes `OUT_DIR/locales.rs`: `sources(id)`, each of a locale's files by its name under
/// the locale's folder ("settings", "platform/macos") with its text, built in.
fn embed_locales() {
    // Read when the script runs, not built into it: worktrees sharing a target folder
    // share this script's binary, and each must embed its own locales.
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("cargo's CARGO_MANIFEST_DIR");
    let root = Path::new(&manifest).join("locales");
    println!("cargo:rerun-if-changed=locales");
    let mut locales: Vec<PathBuf> = std::fs::read_dir(&root)
        .expect("the locales folder")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.is_dir())
        .collect();
    locales.sort();
    let mut arms = String::new();
    for locale in locales {
        let id = locale
            .file_name()
            .and_then(|n| n.to_str())
            .expect("a locale id");
        let mut files = Vec::new();
        ftl_files(&locale, &mut files);
        files.sort();
        let mut rows = String::new();
        for file in files {
            println!("cargo:rerun-if-changed={}", file.display());
            let name = file
                .strip_prefix(&locale)
                .expect("under its locale")
                .with_extension("")
                .to_string_lossy()
                .replace('\\', "/");
            writeln!(
                rows,
                "        ({name:?}, include_str!({:?})),",
                file.display().to_string()
            )
            .unwrap();
        }
        writeln!(arms, "    {id:?} => &[\n{rows}    ],").unwrap();
    }
    let source = format!(
        "/// A locale's files, by name, with their text.\npub(crate) fn sources(id: &str) -> &'static [(&'static str, &'static str)] {{\n    match id {{\n{arms}    _ => &[],\n    }}\n}}\n"
    );
    let out = Path::new(&std::env::var("OUT_DIR").expect("cargo's OUT_DIR")).join("locales.rs");
    std::fs::write(out, source).expect("locales.rs written");
}

/// Every `.ftl` file under `dir`, in its subfolders too.
fn ftl_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("a locale folder").flatten() {
        let path = entry.path();
        if path.is_dir() {
            ftl_files(&path, found);
        } else if path.extension().is_some_and(|kind| kind == "ftl") {
            found.push(path);
        }
    }
}
