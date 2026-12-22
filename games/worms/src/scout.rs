//! Build the two team rows from one hand-aligned animation sheet at boot.
use beton::{Sprite, TextureId, Vec3};
use image::{imageops, RgbaImage};

const CELL: u32 = 48;
// Source rectangle and headband cutoff. The mouth on the falling pose stays red.
const POSES: [(u32, u32, u32, u32, u32); 8] = [
    (50, 20, 300, 388, 174),
    (452, 96, 410, 312, 236),
    (918, 110, 408, 298, 248),
    (1373, 20, 386, 390, 175),
    (34, 670, 394, 206, 762),
    (555, 442, 239, 431, 602),
    (996, 450, 267, 300, 589),
    (1414, 495, 299, 369, 646),
];

pub fn atlas() -> RgbaImage {
    let source = image::load_from_memory(include_bytes!("../assets/worm-scout.png"))
        .expect("scout sprite sheet")
        .into_rgba8();
    let mut atlas = RgbaImage::new(CELL * 8, CELL * 2);
    for (i, (x, y, width, height, band_end)) in POSES.into_iter().enumerate() {
        let frame = imageops::crop_imm(&source, x, y, width, height);
        // Keep a constant scale across poses. Align soles to row 39, so the
        // existing 10-unit body rests on the dirt at 3 texels per world unit.
        let w = (width + 5) / 11;
        let h = (height + 5) / 11;
        let left = i as u32 * CELL + (CELL - w) / 2;
        let top = if i < 5 { 40 - h } else { (CELL - h) / 2 };
        let pixels = imageops::resize(&*frame, w, h, imageops::FilterType::Lanczos3);
        for (u, v, pixel) in pixels.enumerate_pixels() {
            atlas.put_pixel(left + u, top + v, *pixel);
            let mut blue = *pixel;
            let [r, g, b, _] = pixel.0;
            if y + v * height / h < band_end && r > 70 && g < r / 2 && b < r / 2 {
                blue.0[0] = b;
                blue.0[1] = g.max(r / 2);
                blue.0[2] = r;
            }
            atlas.put_pixel(left + u, CELL + top + v, blue);
        }
    }
    atlas
}

pub fn sprite(tex: TextureId, pos: Vec3, frame: u32, team: u8, left: bool) -> Sprite {
    let mut sprite = Sprite::new(tex, pos, [16., 16.]);
    sprite.uv = crate::draw::grid_uv(frame, 8, team.into(), 2, left);
    sprite
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_teams_have_all_poses_with_clear_borders() {
        let sheet = atlas();
        for col in 0..8 {
            let mut changed = 0;
            for y in 0..CELL {
                for x in 0..CELL {
                    let red = sheet.get_pixel(col * CELL + x, y);
                    let blue = sheet.get_pixel(col * CELL + x, y + CELL);
                    assert_eq!(red[3], blue[3]);
                    if x == 0 || x == CELL - 1 || y == 0 || y == CELL - 1 {
                        assert!(red[3] < 16);
                    }
                    if red[3] > 128 && red != blue {
                        changed += 1;
                    }
                }
            }
            assert!(changed > 6, "missing band on pose {col}");
        }
    }
}
