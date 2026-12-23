use sha2::{Digest, Sha256};
use std::{error::Error, fs, io::Cursor, path::Path};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;
pub const WIDTH: u32 = 256;
pub const HEIGHT: u32 = 256;
pub const COUNT: usize = 8;
pub const PIXEL_BYTES: usize = (WIDTH * HEIGHT * 3) as usize;
pub const GROUPS: [&str; 10] = [
    "identical",
    "slightly_modified",
    "visually_similar",
    "unrelated",
    "photos_unrelated",
    "photo_shifted",
    "photo_tinted",
    "screenshots",
    "sprites",
    "photo_mixed_duplicates",
];
pub const SEED: u32 = 0x416c6561;

pub struct Collection {
    pub name: &'static str,
    pub sources: Vec<Vec<u8>>,
    pub pixels: Vec<Vec<u8>>,
}

pub fn encode_png(pixels: &[u8], compression: png::Compression) -> Result<Vec<u8>> {
    encode_square(pixels, compression, WIDTH)
}

pub fn encode_square(pixels: &[u8], compression: png::Compression, side: u32) -> Result<Vec<u8>> {
    let mut encoded = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut encoded, side, side);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(compression);
        encoder.write_header()?.write_image_data(pixels)?;
    }
    Ok(encoded)
}

pub fn decode_png(bytes: &[u8]) -> Result<Vec<u8>> {
    decode_square(bytes, WIDTH)
}

pub fn decode_square(bytes: &[u8], side: u32) -> Result<Vec<u8>> {
    let mut reader = png::Decoder::new(Cursor::new(bytes)).read_info()?;
    let mut pixels = vec![0; reader.output_buffer_size().ok_or("PNG too large")?];
    let info = reader.next_frame(&mut pixels)?;
    if info.width != side
        || info.height != side
        || info.color_type != png::ColorType::Rgb
        || info.bit_depth != png::BitDepth::Eight
        || info.buffer_size() != (side * side * 3) as usize
    {
        return Err("unexpected PNG dimensions or color representation".into());
    }
    reader.finish()?;
    pixels.truncate(info.buffer_size());
    Ok(pixels)
}

fn hash(mut value: u32) -> u32 {
    value ^= value >> 16;
    value = value.wrapping_mul(0x7feb352d);
    value ^= value >> 15;
    value = value.wrapping_mul(0x846ca68b);
    value ^ (value >> 16)
}

// A textured geometric scene with sky, ground, and a building-like rectangle.
fn scene(seed: u32, offset: i32, tint: i32) -> Vec<u8> {
    let mut pixels = Vec::with_capacity(PIXEL_BYTES);
    for y in 0..HEIGHT as i32 {
        for x in 0..WIDTH as i32 {
            let sx = (x + offset).rem_euclid(WIDTH as i32);
            let noise = (hash(seed ^ ((y * 256 + sx) as u32)) % 17) as i32 - 8;
            let horizon = 140 + (seed % 23) as i32;
            let left = 35 + (seed % 55) as i32;
            let base = if sx >= left && sx < left + 100 && (65..190).contains(&y) {
                if (sx - left) % 25 < 13 && (y - 65) % 30 < 16 {
                    [49, 74, 101]
                } else {
                    [167, 142, 105]
                }
            } else if y < horizon {
                [82 + y / 5, 140 + y / 6, 191 + y / 7]
            } else {
                [64 + (sx + y) % 24, 105 + (sx + y) % 32, 57]
            };
            pixels.extend(base.map(|v| (v + noise + tint).clamp(0, 255) as u8));
        }
    }
    pixels
}

fn generate(group: &str, index: usize) -> Vec<u8> {
    match group {
        "identical" => scene(SEED, 0, 0),
        "slightly_modified" => {
            let mut pixels = scene(SEED, 0, 0);
            if index > 0 {
                for y in 30..62 {
                    for x in (index * 19)..(index * 19 + 24) {
                        let start = (y * WIDTH as usize + x) * 3;
                        pixels[start..start + 3].copy_from_slice(&[230, 100, 55]);
                    }
                }
            }
            pixels
        }
        "visually_similar" => scene(SEED, index as i32 * 5, index as i32 * 2),
        "unrelated" => {
            // Independent, deterministic pseudo-random RGB samples form a high-entropy control.
            (0..PIXEL_BYTES)
                .map(|i| {
                    hash(SEED ^ ((index as u32 + 1).wrapping_mul(0x9e3779b9)) ^ i as u32) as u8
                })
                .collect()
        }
        _ => unreachable!(),
    }
}

const PHOTOS: [&str; COUNT] = [
    "astronaut.png",
    "coffee.png",
    "chelsea.png",
    "rocket.jpg",
    "camera.png",
    "clock_motion.png",
    "hubble_deep_field.jpg",
    "retina.jpg",
];
const SCREENSHOTS: [&str; COUNT] = [
    "ui-clock.png",
    "ui-custom3d.png",
    "ui-easymarkeditor.png",
    "ui-imageviewer.png",
    "ui-modals_1.png",
    "ui-modals_2.png",
    "ui-modals_3.png",
    "ui-Sliders.png",
];

fn normalized_asset(root: &Path, name: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(root.join(name))?;
    let expected = include_str!("../assets.tsv")
        .lines()
        .chain(include_str!("../heldout.tsv").lines())
        .skip(1)
        .find_map(|line| {
            let mut fields = line.split('\t');
            (fields.next()? == name).then(|| fields.next()).flatten()
        })
        .ok_or("missing pinned asset entry")?;
    if format!("{:x}", Sha256::digest(&bytes)) != expected {
        return Err(format!("asset checksum mismatch: {name}").into());
    }
    let rgba = image::load_from_memory(&bytes)?.to_rgba8();
    // Composite on opaque white before deterministic nearest-neighbor resizing.
    let rgb = image::RgbImage::from_fn(rgba.width(), rgba.height(), |x, y| {
        let [r, g, b, a] = rgba.get_pixel(x, y).0;
        image::Rgb([r, g, b].map(|value| {
            ((u32::from(value) * u32::from(a) + 255 * (255 - u32::from(a)) + 127) / 255) as u8
        }))
    });
    Ok(
        image::imageops::resize(&rgb, WIDTH, HEIGHT, image::imageops::FilterType::Nearest)
            .into_raw(),
    )
}

fn sprite(index: usize) -> Vec<u8> {
    // Original 32 × 32 pixel-art robot animation, expanded to 256 × 256.
    let step = index % 4;
    let mut pixels = Vec::with_capacity(PIXEL_BYTES);
    for y in 0..HEIGHT as usize {
        for x in 0..WIDTH as usize {
            let (x, y) = (x / 8, y / 8);
            let x = x as i32 - step as i32;
            let color = if (9..22).contains(&x) && (5..15).contains(&y) {
                if y == 9 && (x == 12 || x == 18) {
                    [250, 245, 130]
                } else {
                    [63, 166, 180]
                }
            } else if (11..20).contains(&x) && (15..23).contains(&y) {
                [48, 93, 147]
            } else if (7..11).contains(&x) && (15..20).contains(&y)
                || (20..24).contains(&x) && (15..20).contains(&y)
            {
                [63, 166, 180]
            } else if (23..27).contains(&y) && ((10..14).contains(&x) || (17..21).contains(&x)) {
                [42, 49, 78]
            } else {
                [238, 233, 220]
            };
            pixels.extend(color);
        }
    }
    pixels
}

fn expanded_pixels(
    group: &str,
    index: usize,
    photos: &[Vec<u8>],
    screenshots: &[Vec<u8>],
) -> Vec<u8> {
    match group {
        "photos_unrelated" => photos[index].clone(),
        "photo_shifted" => {
            let mut shifted = Vec::with_capacity(PIXEL_BYTES);
            for row in photos[0].as_chunks::<{ WIDTH as usize * 3 }>().0 {
                let offset = 5 * index * 3;
                shifted.extend_from_slice(&row[offset..]);
                shifted.extend_from_slice(&row[..offset]);
            }
            shifted
        }
        "photo_tinted" => photos[1]
            .iter()
            .map(|v| v.saturating_add(index as u8 * 3))
            .collect(),
        "screenshots" => screenshots[index].clone(),
        "sprites" => sprite(index),
        "photo_mixed_duplicates" => photos[[0, 1, 0, 2, 1, 0, 3, 2][index]].clone(),
        _ => generate(group, index),
    }
}

fn manifest_entry(group: &str, index: usize, bytes: &[u8], pixels: &[u8]) -> String {
    format!(
        "{group},{index},{group}/{index:02}.png,{},{:x},{:x}",
        bytes.len(),
        Sha256::digest(bytes),
        Sha256::digest(pixels)
    )
}

const MANIFEST_HEADER: &str = "collection,index,file,source_bytes,source_sha256,pixel_sha256";

pub fn prepare(root: &Path, assets: Option<&Path>) -> Result<()> {
    let mut photos = Vec::new();
    let mut screenshots = Vec::new();
    let groups = if let Some(assets) = assets {
        for name in PHOTOS {
            photos.push(normalized_asset(assets, name)?);
        }
        for name in SCREENSHOTS {
            screenshots.push(normalized_asset(assets, name)?);
        }
        &GROUPS[..]
    } else {
        &GROUPS[..4]
    };
    fs::create_dir(root)?;
    let mut manifest = format!("{MANIFEST_HEADER}\n");
    for &group in groups {
        fs::create_dir(root.join(group))?;
        for index in 0..COUNT {
            let pixels = expanded_pixels(group, index, &photos, &screenshots);
            let bytes = encode_png(&pixels, png::Compression::Fast)?;
            fs::write(root.join(format!("{group}/{index:02}.png")), &bytes)?;
            manifest.push_str(&manifest_entry(group, index, &bytes, &pixels));
            manifest.push('\n');
        }
    }
    fs::write(root.join("manifest.csv"), manifest)?;
    Ok(())
}

pub fn load(root: &Path) -> Result<Vec<Collection>> {
    let manifest = fs::read_to_string(root.join("manifest.csv"))?;
    let mut lines = manifest.lines();
    if lines.next() != Some(MANIFEST_HEADER) {
        return Err("invalid dataset manifest header".into());
    }
    let entries: Vec<_> = lines.collect();
    let groups = match entries.len() {
        n if n == 4 * COUNT => &GROUPS[..4],
        n if n == GROUPS.len() * COUNT => &GROUPS[..],
        _ => return Err("invalid dataset manifest count".into()),
    };
    groups
        .iter()
        .enumerate()
        .map(|(i, &group)| load_group(root, group, i, &entries))
        .collect()
}

fn load_group(
    root: &Path,
    group: &'static str,
    group_index: usize,
    entries: &[&str],
) -> Result<Collection> {
    let mut sources = Vec::with_capacity(COUNT);
    let mut pixels = Vec::with_capacity(COUNT);
    for index in 0..COUNT {
        let bytes = fs::read(root.join(group).join(format!("{index:02}.png")))?;
        let decoded = decode_png(&bytes)?;
        if GROUPS[..4].contains(&group) && decoded != generate(group, index) {
            return Err(format!("dataset {group}/{index:02} differs from generator").into());
        }
        if entries[group_index * COUNT + index] != manifest_entry(group, index, &bytes, &decoded) {
            return Err(format!("manifest mismatch for {group}/{index:02}").into());
        }
        pixels.push(decoded);
        sources.push(bytes);
    }
    Ok(Collection {
        name: group,
        sources,
        pixels,
    })
}

const HELD: [&str; 3] = ["texture_crops", "texture_edits", "texture_mix"];

pub fn prepare_held(root: &Path, assets: &Path) -> Result<()> {
    let mut textures = Vec::new();
    for name in ["brick.png", "grass.png", "gravel.png"] {
        normalized_asset(assets, name)?; // verify pinned source before using native-scale crops
        let image = image::open(assets.join(name))?.to_rgb8();
        if image.dimensions() != (512, 512) {
            return Err("unexpected texture size".into());
        }
        textures.push(image);
    }
    fs::create_dir(root)?;
    let mut manifest = format!("{MANIFEST_HEADER}\n");
    for group in HELD {
        fs::create_dir(root.join(group))?;
        for i in 0..COUNT {
            let (source, x, y) = match group {
                "texture_crops" => (0, i * 17, i * 9),
                "texture_edits" => (1, 0, 0),
                _ if i < 4 => (2, 0, 0),
                _ => (i % 3, 256, (i - 4) * 64),
            };
            let mut image =
                image::imageops::crop_imm(&textures[source], x as u32, y as u32, WIDTH, HEIGHT)
                    .to_image();
            if group == "texture_edits" && i > 0 {
                for x in i * 25..i * 25 + 48 {
                    for y in 80..128 {
                        image.put_pixel(x as u32, y, image::Rgb([19, 173, 95]));
                    }
                }
            }
            let pixels = image.into_raw();
            let bytes = encode_png(&pixels, png::Compression::Fast)?;
            fs::write(root.join(format!("{group}/{i:02}.png")), &bytes)?;
            manifest.push_str(&manifest_entry(group, i, &bytes, &pixels));
            manifest.push('\n');
        }
    }
    fs::write(root.join("manifest.csv"), manifest)?;
    Ok(())
}

pub fn load_case(root: &Path, name: &str) -> Result<Collection> {
    let manifest = fs::read_to_string(root.join("manifest.csv"))?;
    let mut lines = manifest.lines();
    if lines.next() != Some(MANIFEST_HEADER) {
        return Err("invalid header".into());
    }
    let entries: Vec<_> = lines.collect();
    let groups = if HELD.contains(&name) {
        &HELD[..]
    } else {
        &GROUPS[..]
    };
    if entries.len() != groups.len() * COUNT {
        return Err("invalid manifest length".into());
    }
    let i = groups
        .iter()
        .position(|&g| g == name)
        .ok_or("unknown collection")?;
    load_group(root, groups[i], i, &entries)
}
