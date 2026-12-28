//! Parity judging aids, ported from the old Python scripts
//! (`compare.py`, `side-by-side.py`, manifest heredocs in the
//! capture shell scripts). Same CLI shapes and output formats;
//! the only visual difference is the side-by-side label font
//! (tiny built-in bitmap instead of Pillow's default).

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

pub type Error = Box<dyn std::error::Error>;

/// RGB image, row-major, 3 bytes per pixel (alpha dropped,
/// matching Pillow `convert("RGB")` on RGBA input).
#[derive(Debug)]
pub struct Rgb {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

pub fn load_rgb(path: &Path) -> Result<Rgb, Error> {
    let file = File::open(path)?;
    let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
    // Expand palette/gray/tRNS, strip 16-bit, add alpha: every
    // input normalises to RGBA8, then alpha is dropped.
    decoder.set_transformations(
        png::Transformations::EXPAND | png::Transformations::ALPHA | png::Transformations::STRIP_16,
    );
    let mut reader = decoder.read_info()?;
    let mut buf = vec![0u8; reader.output_buffer_size().ok_or("png too large")?];
    let info = reader.next_frame(&mut buf)?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
        return Err(format!(
            "{}: unsupported png {:?}/{:?} after expansion",
            path.display(),
            info.color_type,
            info.bit_depth
        )
        .into());
    }
    buf.truncate(info.buffer_size());
    let pixels: Vec<u8> = buf
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|c| [c[0], c[1], c[2]])
        .collect();
    Ok(Rgb {
        width: info.width,
        height: info.height,
        pixels,
    })
}

fn save_rgb(path: &Path, img: &Rgb) -> Result<(), Error> {
    let file = File::create(path)?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), img.width, img.height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&img.pixels)?;
    writer.finish()?;
    Ok(())
}

/// Crop to `[x0, y0, x1, y1)`, black-padding outside the frame
/// (Pillow `crop` semantics).
fn crop(img: &Rgb, region: [i64; 4]) -> Result<Rgb, Error> {
    let width = u32::try_from(region[2] - region[0]).map_err(|_| "bad region width")?;
    let height = u32::try_from(region[3] - region[1]).map_err(|_| "bad region height")?;
    let mut pixels = vec![0u8; usize::try_from(width)? * usize::try_from(height)? * 3];
    for y in 0..i64::from(height) {
        let sy = region[1] + y;
        if sy < 0 || sy >= i64::from(img.height) {
            continue;
        }
        for x in 0..i64::from(width) {
            let sx = region[0] + x;
            if sx < 0 || sx >= i64::from(img.width) {
                continue;
            }
            let src =
                (usize::try_from(sy)? * usize::try_from(img.width)? + usize::try_from(sx)?) * 3;
            let dst = (usize::try_from(y)? * usize::try_from(width)? + usize::try_from(x)?) * 3;
            pixels[dst..dst + 3].copy_from_slice(&img.pixels[src..src + 3]);
        }
    }
    Ok(Rgb {
        width,
        height,
        pixels,
    })
}

/// Δ8/255 parity score: % pixels within 8 per channel.
pub fn score(reference: &Rgb, new: &Rgb) -> Result<f64, Error> {
    if (reference.width, reference.height) != (new.width, new.height) {
        return Err(format!(
            "size mismatch ({}, {}) vs ({}, {})",
            reference.width, reference.height, new.width, new.height
        )
        .into());
    }
    let total = reference.pixels.len() / 3;
    if total == 0 {
        return Err("empty image".into());
    }
    let ok = reference
        .pixels
        .as_chunks::<3>()
        .0
        .iter()
        .zip(new.pixels.as_chunks::<3>().0)
        .filter(|(a, b)| a.iter().zip(b.iter()).all(|(x, y)| x.abs_diff(*y) <= 8))
        .count();
    #[expect(
        clippy::cast_precision_loss,
        reason = "pixel counts are far below f64 exact-integer range"
    )]
    Ok(100.0 * ok as f64 / total as f64)
}

pub fn compare(args: &[String]) -> Result<(), Error> {
    let mut paths: Vec<&String> = Vec::new();
    let mut region: Option<[i64; 4]> = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let value = if let Some(v) = arg.strip_prefix("--region=") {
            Some(v.to_owned())
        } else if arg == "--region" {
            iter.next().cloned()
        } else {
            paths.push(arg);
            None
        };
        if let Some(value) = value {
            let parts: Vec<i64> = value
                .split(',')
                .map(str::parse)
                .collect::<Result<_, _>>()
                .map_err(|_| "bad --region, want X0,Y0,X1,Y1")?;
            region = Some(
                parts
                    .try_into()
                    .map_err(|_| "bad --region, want X0,Y0,X1,Y1")?,
            );
        }
    }
    if paths.len() != 2 {
        return Err("usage: xtask compare REF NEW [--region=X0,Y0,X1,Y1]".into());
    }
    let mut reference = load_rgb(Path::new(paths[0]))?;
    let mut new = load_rgb(Path::new(paths[1]))?;
    if let Some(region) = region {
        reference = crop(&reference, region)?;
        new = crop(&new, region)?;
    }
    println!("{:.2}", score(&reference, &new)?);
    Ok(())
}

const LABEL_H: u32 = 28;

fn labelled(img: &Rgb, label: &str) -> Result<Rgb, Error> {
    let height = img.height + LABEL_H;
    let mut pixels = vec![24u8; usize::try_from(img.width)? * usize::try_from(height)? * 3];
    let row = usize::try_from(img.width)? * 3;
    let dst = usize::try_from(LABEL_H)? * row;
    pixels[dst..dst + img.pixels.len()].copy_from_slice(&img.pixels);
    let mut out = Rgb {
        width: img.width,
        height,
        pixels,
    };
    draw_label(&mut out, label);
    Ok(out)
}

/// 5x7 bitmap glyphs (rows, MSB = leftmost of 5) for the label
/// charset only. Unknown chars render as spaces.
fn glyph(c: char) -> [u8; 7] {
    match c {
        '1' => [0x04, 0x0c, 0x04, 0x04, 0x04, 0x04, 0x0e],
        '2' => [0x0e, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1f],
        '4' => [0x02, 0x06, 0x0a, 0x12, 0x1f, 0x02, 0x02],
        '8' => [0x0e, 0x11, 0x11, 0x0e, 0x11, 0x11, 0x0e],
        '-' => [0, 0, 0, 0x1f, 0, 0, 0],
        'a' => [0, 0, 0x0e, 0x01, 0x0f, 0x11, 0x0f],
        'b' => [0x10, 0x10, 0x16, 0x19, 0x11, 0x11, 0x1e],
        'c' => [0, 0, 0x0e, 0x11, 0x10, 0x11, 0x0e],
        'd' => [0x01, 0x01, 0x0d, 0x13, 0x11, 0x11, 0x0f],
        'e' => [0, 0, 0x0e, 0x11, 0x1f, 0x10, 0x0e],
        'f' => [0x06, 0x08, 0x1e, 0x08, 0x08, 0x08, 0x08],
        'g' => [0, 0x0f, 0x11, 0x11, 0x0f, 0x01, 0x0e],
        'h' => [0x10, 0x10, 0x16, 0x19, 0x11, 0x11, 0x11],
        'i' => [0x04, 0, 0x0c, 0x04, 0x04, 0x04, 0x0e],
        'k' => [0x10, 0x10, 0x12, 0x14, 0x18, 0x14, 0x12],
        'l' => [0x0c, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0e],
        'n' => [0, 0, 0x16, 0x19, 0x11, 0x11, 0x11],
        'o' => [0, 0, 0x0e, 0x11, 0x11, 0x11, 0x0e],
        'r' => [0, 0, 0x16, 0x19, 0x10, 0x10, 0x10],
        't' => [0x08, 0x08, 0x1c, 0x08, 0x08, 0x09, 0x06],
        'u' => [0, 0, 0x11, 0x11, 0x11, 0x13, 0x0d],
        'v' => [0, 0, 0x11, 0x11, 0x11, 0x0a, 0x04],
        _ => [0; 7],
    }
}

fn draw_label(img: &mut Rgb, label: &str) {
    // 2x scale at (10, 7), fill (240, 240, 240): same placement
    // and colour as the Pillow original.
    for (i, c) in label.chars().enumerate() {
        let rows = glyph(c);
        for (y, bits) in rows.iter().enumerate() {
            for x in 0..5usize {
                if bits & (0x10 >> x) == 0 {
                    continue;
                }
                for dy in 0..2usize {
                    for dx in 0..2usize {
                        let px = 10 + i * 12 + x * 2 + dx;
                        let py = 7 + y * 2 + dy;
                        if px < img.width as usize && py < LABEL_H as usize {
                            let at = (py * img.width as usize + px) * 3;
                            img.pixels[at..at + 3].fill(240);
                        }
                    }
                }
            }
        }
    }
}

pub fn side_by_side(args: &[String]) -> Result<(), Error> {
    if args.len() != 5 {
        return Err(
            "usage: xtask side-by-side REF_LIGHT REF_DARK NEW_LIGHT NEW_DARK OUT.png".into(),
        );
    }
    let cells = [
        labelled(&load_rgb(Path::new(&args[0]))?, "v1 reference - light")?,
        labelled(&load_rgb(Path::new(&args[2]))?, "koko-rune - light")?,
        labelled(&load_rgb(Path::new(&args[1]))?, "v1 reference - dark")?,
        labelled(&load_rgb(Path::new(&args[3]))?, "koko-rune - dark")?,
    ];
    let width = cells[0].width + cells[1].width;
    let height = cells[0].height + cells[2].height;
    let mut sheet = Rgb {
        width,
        height,
        pixels: vec![24u8; usize::try_from(width)? * usize::try_from(height)? * 3],
    };
    let origins = [
        (0u32, 0u32),
        (cells[0].width, 0),
        (0, cells[0].height),
        (cells[0].width, cells[0].height),
    ];
    for (cell, (ox, oy)) in cells.iter().zip(origins) {
        for y in 0..cell.height {
            let src = usize::try_from(y)? * usize::try_from(cell.width)? * 3;
            let dst =
                (usize::try_from(oy + y)? * usize::try_from(width)? + usize::try_from(ox)?) * 3;
            let len = usize::try_from(cell.width)? * 3;
            sheet.pixels[dst..dst + len].copy_from_slice(&cell.pixels[src..src + len]);
        }
    }
    save_rgb(Path::new(&args[4]), &sheet)?;
    println!("wrote {} {}x{}", args[4], sheet.width, sheet.height);
    Ok(())
}

/// Verify a captured PNG is 1280x820 (IHDR) and record it.
fn manifest_entry(dir: &Path, name: &str, files: &mut Map<String, Value>) -> Result<(), Error> {
    let data = std::fs::read(dir.join(name))?;
    if data.len() < 24 || data[..8] != *b"\x89PNG\r\n\x1a\n" {
        return Err(format!("{name}: not a PNG").into());
    }
    let dim = |at: usize| u32::from_be_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]);
    let (width, height) = (dim(16), dim(20));
    if (width, height) != (1280, 820) {
        return Err(format!("{name}: {width}x{height}, want 1280x820").into());
    }
    files.insert(
        name.to_owned(),
        json!({"width": width, "height": height, "bytes": data.len()}),
    );
    Ok(())
}

fn write_manifest(dir: &Path, manifest: &Value) -> Result<(), Error> {
    let mut file = File::create(dir.join("manifest.json"))?;
    file.write_all(serde_json::to_string_pretty(manifest)?.as_bytes())?;
    file.write_all(b"\n")?;
    Ok(())
}

/// Reference dir for a v1 rev: `reference-<short7>`, matching
/// what the capture harness writes. Hardcoding the previous
/// pin here broke every manifest step after the 3a8730e
/// retarget (capture wrote reference-6b5042c/, manifest
/// looked in reference-04b022b/).
fn reference_dir(rev: &str) -> Result<String, Error> {
    let short = rev.get(..7).ok_or("v1 rev too short")?;
    if !short.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("v1 rev not hex: {rev}").into());
    }
    Ok(format!("reference-{short}"))
}

pub fn manifest_sidebar(args: &[String]) -> Result<(), Error> {
    if args.len() != 2 {
        return Err("usage: xtask manifest-sidebar OUT_DIR V1_REV".into());
    }
    let out = PathBuf::from(&args[0]);
    let mut files = Map::new();
    for theme in ["light", "dark"] {
        manifest_entry(&out, &format!("selected-{theme}-1280x820.png"), &mut files)?;
    }
    let names: Vec<&String> = files.keys().collect();
    write_manifest(
        &out,
        &json!({
            "v1_repo": "efrizalde/koko",
            "v1_rev": args[1],
            "scene": "sidebar-selected",
            "size": [1280, 820],
            "seed": "fakedaemon sidebar profile (audit 7.2)",
            "material": "solid",
            "files": files,
        }),
    )?;
    println!(
        "refs: verified {}",
        names
            .iter()
            .map(|n| n.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    );
    Ok(())
}

pub fn manifest_r2(args: &[String]) -> Result<(), Error> {
    if args.len() != 2 {
        return Err("usage: xtask manifest-r2 OUT_ROOT V1_REV".into());
    }
    let out = PathBuf::from(&args[0]);
    let surfaces: [(&str, Vec<String>, &str); 2] = [
        (
            "transcript",
            ["light", "dark"]
                .iter()
                .map(|t| format!("rich-bottom-{t}-1280x820.png"))
                .collect(),
            "fakedaemon full profile, Transcript parity fixture tail",
        ),
        (
            "composer",
            ["draft", "model-picker"]
                .iter()
                .flat_map(|s| {
                    ["light", "dark"]
                        .iter()
                        .map(move |t| format!("{s}-{t}-1280x820.png"))
                })
                .collect(),
            "fakedaemon composer profile, Free-chat draft, stored Codex/GPT-6.1-Sol/Low choices",
        ),
    ];
    for (surface, names, seed) in surfaces {
        let dir = out.join(surface).join(reference_dir(&args[1])?);
        let mut files = Map::new();
        for name in &names {
            manifest_entry(&dir, name, &mut files)?;
        }
        write_manifest(
            &dir,
            &json!({
                "v1_repo": "efrizalde/koko",
                "v1_rev": args[1],
                "surface": surface,
                "size": [1280, 820],
                "seed": seed,
                "material": "solid",
                "files": files,
            }),
        )?;
        println!("refs: verified {surface} {}", names.join(", "));
    }
    Ok(())
}

pub fn manifest_dock(args: &[String]) -> Result<(), Error> {
    if args.len() != 2 {
        return Err("usage: xtask manifest-dock OUT_ROOT V1_REV".into());
    }
    let dir = PathBuf::from(&args[0])
        .join("dock")
        .join(reference_dir(&args[1])?);
    let mut files = Map::new();
    let mut names = Vec::new();
    for scene in [
        "changes", "history", "files", "editor", "pulls", "previews", "notes",
    ] {
        for theme in ["light", "dark"] {
            let name = format!("{scene}-{theme}-1280x820.png");
            manifest_entry(&dir, &name, &mut files)?;
            names.push(name);
        }
    }
    write_manifest(
        &dir,
        &json!({
            "v1_repo": "efrizalde/koko",
            "v1_rev": args[1],
            "surface": "dock",
            "size": [1280, 820],
            "seed": "fakedaemon full profile + R3 dock seed, Transcript parity fixture thread",
            "material": "solid",
            "files": files,
        }),
    )?;
    println!("refs: verified dock {}", names.join(", "));
    Ok(())
}

pub fn manifest_r4(args: &[String]) -> Result<(), Error> {
    if args.len() != 2 {
        return Err("usage: xtask manifest-r4 OUT_ROOT V1_REV".into());
    }
    let dir = PathBuf::from(&args[0])
        .join("r4")
        .join(reference_dir(&args[1])?);
    let mut files = Map::new();
    let mut names = Vec::new();
    for scene in [
        "settings-general",
        "settings-appearance",
        "settings-agents",
        "settings-accounts",
        "requests",
        "schedules",
    ] {
        for theme in ["light", "dark"] {
            let name = format!("{scene}-{theme}-1280x820.png");
            manifest_entry(&dir, &name, &mut files)?;
            names.push(name);
        }
    }
    write_manifest(
        &dir,
        &json!({
            "v1_repo": "efrizalde/koko",
            "v1_rev": args[1],
            "surface": "r4",
            "size": [1280, 820],
            "seed": "fakedaemon r4 profile, Fix the flaky checkout test thread",
            "material": "solid",
            "files": files,
        }),
    )?;
    println!("refs: verified r4 {}", names.join(", "));
    Ok(())
}

pub fn manifest_r5(args: &[String]) -> Result<(), Error> {
    if args.len() != 2 {
        return Err("usage: xtask manifest-r5 OUT_ROOT V1_REV".into());
    }
    let dir = PathBuf::from(&args[0])
        .join("r5")
        .join(reference_dir(&args[1])?);
    let mut files = Map::new();
    let mut names = Vec::new();
    for scene in [
        "palette",
        "find",
        "onboarding",
        "machines",
        "terminal",
        "tasks",
        "projects",
    ] {
        for theme in ["light", "dark"] {
            let name = format!("{scene}-{theme}-1280x820.png");
            manifest_entry(&dir, &name, &mut files)?;
            names.push(name);
        }
    }
    write_manifest(
        &dir,
        &json!({
            "v1_repo": "efrizalde/koko",
            "v1_rev": args[1],
            "surface": "r5",
            "size": [1280, 820],
            "seed": "fakedaemon r5 profile, Transcript parity fixture thread",
            "material": "solid",
            "files": files,
        }),
    )?;
    println!("refs: verified r5 {}", names.join(", "));
    Ok(())
}

/// v0.5.2 surfaces first captured in r58: the Rune seeded
/// scenes that had no v1 ref (worktree groups, Storage
/// worktrees, Usage Profile, queued tray, skill
/// insert-as-text, startup-failed). Scene names match the
/// Rune `--scene` names so compare pairs line up; the
/// denominator grows by these 12 frames only once a
/// reviewed capture lands under `parity/v052/`.
pub fn manifest_v052(args: &[String]) -> Result<(), Error> {
    if args.len() != 2 {
        return Err("usage: xtask manifest-v052 OUT_ROOT V1_REV".into());
    }
    let dir = PathBuf::from(&args[0])
        .join("v052")
        .join(reference_dir(&args[1])?);
    let mut files = Map::new();
    let mut names = Vec::new();
    for scene in [
        "projects-worktrees",
        "settings-storage",
        "usage-profile",
        "queued-tray",
        "composer-skill-insert",
        "startup-failed",
    ] {
        for theme in ["light", "dark"] {
            let name = format!("{scene}-{theme}-1280x820.png");
            manifest_entry(&dir, &name, &mut files)?;
            names.push(name);
        }
    }
    write_manifest(
        &dir,
        &json!({
            "v1_repo": "efrizalde/koko",
            "v1_rev": args[1],
            "surface": "v052",
            "size": [1280, 820],
            "seed": "fakedaemon v052 profile, Transcript parity fixture thread; startup-failed from a no-daemon launch",
            "material": "solid",
            "files": files,
        }),
    )?;
    println!("refs: verified v052 {}", names.join(", "));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgb(width: u32, height: u32, px: [u8; 3]) -> Rgb {
        Rgb {
            width,
            height,
            pixels: px.repeat(usize::try_from(width * height).unwrap()),
        }
    }

    #[test]
    fn reference_dir_from_rev() {
        assert_eq!(
            reference_dir("6b5042ce0c87edec6bdc500f44cbbdac98d2bc85").unwrap(),
            "reference-6b5042c"
        );
        assert!(reference_dir("xyz").is_err());
        assert!(reference_dir("not-hex!").is_err());
    }

    #[test]
    fn score_delta8() {
        let a = rgb(2, 1, [100, 100, 100]);
        let mut b = rgb(2, 1, [108, 92, 100]);
        assert_eq!(score(&a, &b).unwrap(), 100.0);
        b.pixels[0] = 109;
        assert_eq!(score(&a, &b).unwrap(), 50.0);
        assert!(score(&a, &rgb(1, 1, [0, 0, 0])).is_err());
    }

    #[test]
    fn crop_pads_black() {
        let a = rgb(2, 2, [10, 20, 30]);
        let c = crop(&a, [-1, 0, 1, 1]).unwrap();
        assert_eq!((c.width, c.height), (2, 1));
        assert_eq!(c.pixels, vec![0, 0, 0, 10, 20, 30]);
    }

    #[test]
    fn png_round_trip_and_label() {
        let dir = std::env::temp_dir().join(format!("xtask-parity-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("a.png");
        save_rgb(&path, &rgb(200, 3, [1, 2, 3])).unwrap();
        let back = load_rgb(&path).unwrap();
        assert_eq!((back.width, back.height), (200, 3));
        assert_eq!(back.pixels, rgb(200, 3, [1, 2, 3]).pixels);
        let cell = labelled(&back, "koko-rune - light").unwrap();
        assert_eq!(cell.height, 3 + LABEL_H);
        // Label ink present in the bar, image untouched below it.
        assert!(cell.pixels[..usize::try_from(LABEL_H).unwrap() * 600].contains(&240));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
