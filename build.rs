#[path = "src/icon.rs"]
mod icon;
use std::{env, fs, path::PathBuf, process::Command};

// ICO images are bottom-up 32-bit BGRA bitmaps followed by a 1-bit AND mask.
fn windows_icon() -> Vec<u8> {
    let sizes = [16u32, 20, 24, 32, 40, 48, 64, 96, 128, 256];
    let mut file = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut bitmaps = Vec::new();
    for size in sizes {
        let offset = 6 + 16 * sizes.len() + bitmaps.len();
        let stride = size.div_ceil(32) * 4;
        let length = 40 + size * (4 * size + stride);
        file.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        file.extend(length.to_le_bytes());
        file.extend((offset as u32).to_le_bytes());
        for word in [
            40,
            size,
            size * 2,
            0x00200001,
            0,
            4 * size * size,
            0,
            0,
            0,
            0,
        ] {
            bitmaps.extend(word.to_le_bytes());
        }
        let mut mask = vec![0u8; (stride * size) as usize];
        let rgba = icon::pixels(size);
        for (y, row) in rgba.chunks_exact(size as usize * 4).rev().enumerate() {
            for (x, &[r, g, b, a]) in row.as_chunks::<4>().0.iter().enumerate() {
                bitmaps.extend([b, g, r, a]);
                if a == 0 {
                    mask[y * stride as usize + x / 8] |= 0x80 >> (x % 8);
                }
            }
        }
        bitmaps.extend(mask);
    }
    file.extend(bitmaps);
    file
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/icon.rs");
    println!("cargo:rerun-if-changed=windows.rc");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("retube.ico"), windows_icon()).unwrap();
    let numeric = concat!(
        env!("CARGO_PKG_VERSION_MAJOR"),
        ",",
        env!("CARGO_PKG_VERSION_MINOR"),
        ",",
        env!("CARGO_PKG_VERSION_PATCH"),
        ",0"
    );
    let resource = include_str!("windows.rc")
        .replace("@NUMERIC_VERSION@", numeric)
        .replace("@VERSION@", env!("CARGO_PKG_VERSION"));
    fs::write(out.join("retube.rc"), resource).unwrap();
    let status = Command::new("windres")
        .current_dir(&out)
        .args(["-i", "retube.rc", "-O", "coff", "-o", "retube-res.o"])
        .status()
        .expect("Install MSYS2 MinGW64 binutils and add it to PATH");
    assert!(status.success(), "Windows resource compilation failed");
    println!(
        "cargo:rustc-link-arg={}",
        out.join("retube-res.o").display()
    );
}
