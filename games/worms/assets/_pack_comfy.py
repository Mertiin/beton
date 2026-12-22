"""Key flat backgrounds from SDXL outs and pack game atlases."""

from __future__ import annotations

import argparse
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent


def is_magenta(r: int, g: int, b: int) -> bool:
    return r > 180 and g < 90 and b > 70 and r - g > 80 and b - g > 40


def sample_bg(im: Image.Image) -> list[tuple[int, int, int]]:
    w, h = im.size
    pts = [(2, 2), (w - 3, 2), (2, h - 3), (w - 3, h - 3), (w // 2, 2), (2, h // 2)]
    return [im.getpixel(p)[:3] for p in pts]


def near_bg(rgb: tuple[int, int, int], bgs: list[tuple[int, int, int]], tol: int = 52) -> bool:
    r, g, b = rgb
    if is_magenta(r, g, b):
        return True
    if r > 245 and g > 245 and b > 245:
        return True
    for br, bg, bb in bgs:
        if abs(r - br) + abs(g - bg) + abs(b - bb) <= tol:
            return True
    return False


def key_bg(im: Image.Image) -> Image.Image:
    rgba = im.convert("RGBA")
    bgs = sample_bg(rgba)
    px = rgba.load()
    w, h = rgba.size
    for y in range(h):
        for x in range(w):
            r, g, b, a = px[x, y]
            if a == 0 or near_bg((r, g, b), bgs):
                px[x, y] = (0, 0, 0, 0)
    return rgba


def content_bbox(im: Image.Image, pad: int = 2) -> tuple[int, int, int, int]:
    alpha = im.split()[-1]
    box = alpha.getbbox()
    if not box:
        return 0, 0, im.width, im.height
    x0, y0, x1, y1 = box
    return (
        max(0, x0 - pad),
        max(0, y0 - pad),
        min(im.width, x1 + pad),
        min(im.height, y1 + pad),
    )


def fit_bottom(im: Image.Image, cw: int, ch: int) -> Image.Image:
    keyed = key_bg(im)
    box = content_bbox(keyed)
    cropped = keyed.crop(box)
    scale = min(cw / max(1, cropped.width), ch / max(1, cropped.height))
    tw = max(1, int(cropped.width * scale))
    th = max(1, int(cropped.height * scale))
    scaled = cropped.resize((tw, th), Image.Resampling.NEAREST)
    cell = Image.new("RGBA", (cw, ch), (0, 0, 0, 0))
    cell.paste(scaled, ((cw - tw) // 2, ch - th), scaled)
    return cell


def fit_center(im: Image.Image, cw: int, ch: int) -> Image.Image:
    keyed = key_bg(im)
    box = content_bbox(keyed)
    cropped = keyed.crop(box)
    scale = min(cw / max(1, cropped.width), ch / max(1, cropped.height))
    tw = max(1, int(cropped.width * scale))
    th = max(1, int(cropped.height * scale))
    scaled = cropped.resize((tw, th), Image.Resampling.NEAREST)
    cell = Image.new("RGBA", (cw, ch), (0, 0, 0, 0))
    cell.paste(scaled, ((cw - tw) // 2, (ch - th) // 2), scaled)
    return cell


def pack_worm(paths: list[Path], cw: int = 32, ch: int = 48) -> None:
    """Larger cells keep Pixel Art XL detail; UVs only care about column count."""
    cols = 8
    assert len(paths) == cols
    sheet = Image.new("RGBA", (cols * cw, ch), (0, 0, 0, 0))
    for i, p in enumerate(paths):
        # Intermediate downscale preserves chunky pixels better than one huge jump.
        keyed = key_bg(Image.open(p))
        box = content_bbox(keyed)
        cropped = keyed.crop(box)
        mid_w = max(cw * 2, min(128, cropped.width // 4 * 4 or cw * 2))
        mid_h = max(ch * 2, int(mid_w * cropped.height / max(1, cropped.width)))
        mid = cropped.resize((mid_w, mid_h), Image.Resampling.NEAREST)
        scale = min(cw / max(1, mid.width), ch / max(1, mid.height))
        tw = max(1, int(mid.width * scale))
        th = max(1, int(mid.height * scale))
        scaled = mid.resize((tw, th), Image.Resampling.NEAREST)
        cell = Image.new("RGBA", (cw, ch), (0, 0, 0, 0))
        cell.paste(scaled, ((cw - tw) // 2, ch - th), scaled)
        sheet.paste(cell, (i * cw, 0), cell)
    out = ROOT / "worm.png"
    sheet.save(out)
    print("wrote", out, f"({cols * cw}x{ch})")


def pack_panel(path: Path) -> None:
    out = ROOT / "ui_panel.png"
    fit_center(Image.open(path), 64, 64).save(out)
    print("wrote", out)


def pack_slots(paths: list[Path]) -> None:
    assert len(paths) == 3
    sheet = Image.new("RGBA", (96, 32), (0, 0, 0, 0))
    for i, p in enumerate(paths):
        cell = fit_center(Image.open(p), 32, 32)
        sheet.paste(cell, (i * 32, 0), cell)
    out = ROOT / "ui_slot.png"
    sheet.save(out)
    print("wrote", out)


def pack_wind(plate: Path, arrow: Path, flash: Path) -> None:
    sheet = Image.new("RGBA", (72, 24), (0, 0, 0, 0))
    sheet.paste(fit_center(Image.open(plate), 40, 24), (0, 0), fit_center(Image.open(plate), 40, 24))
    a = fit_center(Image.open(arrow), 16, 12)
    f = fit_center(Image.open(flash), 16, 12)
    sheet.paste(a, (40, 6), a)
    sheet.paste(f, (56, 6), f)
    out = ROOT / "wind.png"
    sheet.save(out)
    print("wrote", out)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--worm", nargs=8, type=Path)
    ap.add_argument("--panel", type=Path)
    ap.add_argument("--slots", nargs=3, type=Path)
    ap.add_argument("--wind-plate", type=Path)
    ap.add_argument("--wind-arrow", type=Path)
    ap.add_argument("--wind-flash", type=Path)
    args = ap.parse_args()
    if args.worm:
        pack_worm(args.worm)
    if args.panel:
        pack_panel(args.panel)
    if args.slots:
        pack_slots(args.slots)
    if args.wind_plate and args.wind_arrow and args.wind_flash:
        pack_wind(args.wind_plate, args.wind_arrow, args.wind_flash)


if __name__ == "__main__":
    main()
