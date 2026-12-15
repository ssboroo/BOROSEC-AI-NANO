use std::{env, fs, path::PathBuf};

fn main() {
    // Generate a small valid 32x32 ICO during the build so a binary icon asset
    // does not need to be committed separately.
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let icon_dir = manifest_dir.join("icons");
    fs::create_dir_all(&icon_dir).expect("create icon directory");

    let mut dib = Vec::with_capacity(40 + 32 * 32 * 4 + 32 * 4);
    dib.extend_from_slice(&40u32.to_le_bytes()); // BITMAPINFOHEADER
    dib.extend_from_slice(&32i32.to_le_bytes()); // width
    dib.extend_from_slice(&64i32.to_le_bytes()); // doubled height: XOR + AND masks
    dib.extend_from_slice(&1u16.to_le_bytes());
    dib.extend_from_slice(&32u16.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    dib.extend_from_slice(&(32u32 * 32 * 4).to_le_bytes());
    dib.extend_from_slice(&0i32.to_le_bytes());
    dib.extend_from_slice(&0i32.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());

    // Dark navy tile with a simple gold B glyph, stored bottom-up as BGRA.
    for y in (0..32).rev() {
        for x in 0..32 {
            let stem = (7..11).contains(&x) && (5..27).contains(&y);
            let top = (7..23).contains(&x) && (5..9).contains(&y);
            let middle = (7..23).contains(&x) && (15..19).contains(&y);
            let bottom = (7..23).contains(&x) && (23..27).contains(&y);
            let right_top = (19..23).contains(&x) && (8..17).contains(&y);
            let right_bottom = (19..23).contains(&x) && (17..24).contains(&y);
            let gold = stem || top || middle || bottom || right_top || right_bottom;
            if gold {
                dib.extend_from_slice(&[0x30, 0xC8, 0xF5, 0xFF]);
            } else {
                dib.extend_from_slice(&[0x24, 0x19, 0x10, 0xFF]);
            }
        }
    }
    // 1-bit AND mask: 32 rows, 4 bytes per row.
    dib.extend(std::iter::repeat(0u8).take(32 * 4));

    let mut ico = Vec::with_capacity(22 + dib.len());
    ico.extend_from_slice(&[0, 0, 1, 0, 1, 0]); // ICONDIR, one image
    ico.extend_from_slice(&[32, 32, 0, 0]); // image dimensions and palette
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&32u16.to_le_bytes());
    ico.extend_from_slice(&(dib.len() as u32).to_le_bytes());
    ico.extend_from_slice(&22u32.to_le_bytes());
    ico.extend_from_slice(&dib);

    fs::write(icon_dir.join("icon.ico"), ico).expect("write generated application icon");
    tauri_build::build()
}
