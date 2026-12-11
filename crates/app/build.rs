//! Not in the original: the Windows executable carries the game's icon (assets/icon.ico, made by
//! tools/icon/icon.py) and its name, for Explorer, the taskbar and the shortcuts. Without a
//! resource compiler the build goes on with a warning and the default icon.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let icon = manifest.join("assets").join("icon.ico").to_string_lossy().replace('\\', "/");
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let numbers: Vec<u16> = version.split(['.', '-']).filter_map(|n| n.parse().ok()).chain([0; 4]).take(4).collect();
    let commas = numbers.iter().map(u16::to_string).collect::<Vec<_>>().join(",");
    let rc = out.join("app.rc");
    std::fs::write(
        &rc,
        format!(
            "1 ICON \"{icon}\"\n\
             1 VERSIONINFO\nFILEVERSION {commas}\nPRODUCTVERSION {commas}\nBEGIN\n\
             BLOCK \"StringFileInfo\"\nBEGIN\nBLOCK \"041604b0\"\nBEGIN\n\
             VALUE \"FileDescription\", \"TotalFoot\"\nVALUE \"ProductName\", \"TotalFoot\"\n\
             VALUE \"FileVersion\", \"{version}\"\nVALUE \"ProductVersion\", \"{version}\"\n\
             VALUE \"OriginalFilename\", \"totalfoot.exe\"\nEND\nEND\n\
             BLOCK \"VarFileInfo\"\nBEGIN\nVALUE \"Translation\", 0x0416, 1200\nEND\nEND\n"
        ),
    )
    .unwrap();
    let (tool, args, output) = if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        let res = out.join("app.res");
        ("rc.exe".to_owned(), vec!["/nologo".to_owned(), format!("/fo{}", res.display()), rc.display().to_string()], res)
    } else {
        // MinGW: the cross windres from Linux, plain windres on Windows
        let arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap();
        let default = if cfg!(windows) { "windres".to_owned() } else { format!("{arch}-w64-mingw32-windres") };
        let obj = out.join("app-res.o");
        let args = vec!["-O".to_owned(), "coff".to_owned(), "-i".to_owned(), rc.display().to_string(), "-o".to_owned(), obj.display().to_string()];
        (env::var("WINDRES").unwrap_or(default), args, obj)
    };
    match Command::new(&tool).args(&args).status() {
        Ok(s) if s.success() => println!("cargo:rustc-link-arg-bins={}", output.display()),
        Ok(s) => println!("cargo:warning={tool} failed ({s}): the executable keeps the default icon"),
        Err(e) => println!("cargo:warning={tool} not found ({e}): the executable keeps the default icon"),
    }
}
