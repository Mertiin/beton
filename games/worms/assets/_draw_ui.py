"""Procedural HUD chrome for worms: panel, weapon slots, wind meter.

Run:

    python games/worms/assets/_draw_ui.py
"""

import struct
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent

CLEAR = (0, 0, 0, 0)
OUTLINE = (28, 18, 22, 255)
PANEL_FILL = (42, 58, 96, 255)
PANEL_FILL_DK = (28, 40, 68, 255)
PANEL_HI = (92, 120, 168, 255)
PANEL_LO = (18, 26, 44, 255)
GOLD = (232, 196, 64, 255)
GOLD_DK = (168, 120, 28, 255)
SLOT = (36, 52, 88, 255)
SLOT_DK = (22, 32, 56, 255)
SLOT_DIS = (48, 48, 56, 255)
ARROW = (240, 72, 48, 255)
ARROW_FLASH = (255, 220, 120, 255)
METER = (24, 28, 40, 255)
METER_BORDER = (90, 96, 110, 255)


def write_png(path, w, h, rgba):
    def chunk(tag, data):
        return (
            struct.pack(">I", len(data))
            + tag
            + data
            + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
        )

    raw = b"".join(b"\x00" + bytes(rgba[y * w * 4 : (y + 1) * w * 4]) for y in range(h))
    ihdr = struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)
    png = (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )
    path.write_bytes(png)


def blank(w, h, color=CLEAR):
    return [c for _ in range(w * h) for c in color]


def put(buf, w, x, y, color):
    if x < 0 or y < 0 or x >= w:
        return
    h = len(buf) // (w * 4)
    if y >= h:
        return
    i = (y * w + x) * 4
    buf[i : i + 4] = list(color)


def fill_rect(buf, w, x0, y0, x1, y1, color):
    for y in range(y0, y1):
        for x in range(x0, x1):
            put(buf, w, x, y, color)


def bevel_rect(buf, w, x0, y0, x1, y1, fill, hi, lo, outline=OUTLINE):
    fill_rect(buf, w, x0, y0, x1, y1, fill)
    for x in range(x0, x1):
        put(buf, w, x, y0, hi)
        put(buf, w, x, y0 + 1, hi)
        put(buf, w, x, y1 - 1, lo)
        put(buf, w, x, y1 - 2, lo)
    for y in range(y0, y1):
        put(buf, w, x0, y, hi)
        put(buf, w, x0 + 1, y, hi)
        put(buf, w, x1 - 1, y, lo)
        put(buf, w, x1 - 2, y, lo)
    for x in range(x0, x1):
        put(buf, w, x, y0, outline)
        put(buf, w, x, y1 - 1, outline)
    for y in range(y0, y1):
        put(buf, w, x0, y, outline)
        put(buf, w, x1 - 1, y, outline)


def stud(buf, w, cx, cy):
    put(buf, w, cx, cy, GOLD)
    put(buf, w, cx + 1, cy, GOLD_DK)
    put(buf, w, cx, cy + 1, GOLD_DK)
    put(buf, w, cx - 1, cy, OUTLINE)
    put(buf, w, cx + 2, cy, OUTLINE)
    put(buf, w, cx, cy - 1, OUTLINE)
    put(buf, w, cx, cy + 2, OUTLINE)


def grain(buf, w, h, seed=1):
    for y in range(h):
        for x in range(w):
            n = (x * 374761393 + y * 668265263 + seed) & 0xFFFFFFFF
            n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF
            v = (n ^ (n >> 16)) & 0xFF
            if v < 18:
                i = (y * w + x) * 4
                if buf[i + 3] > 0:
                    buf[i] = max(0, buf[i] - 10)
                    buf[i + 1] = max(0, buf[i + 1] - 8)
                    buf[i + 2] = max(0, buf[i + 2] - 6)


def make_panel():
    w = h = 64
    buf = blank(w, h)
    bevel_rect(buf, w, 0, 0, w, h, PANEL_FILL, PANEL_HI, PANEL_LO)
    # Inner well.
    bevel_rect(buf, w, 6, 6, w - 6, h - 6, PANEL_FILL_DK, PANEL_LO, PANEL_HI)
    for cx, cy in ((4, 4), (w - 5, 4), (4, h - 5), (w - 5, h - 5)):
        stud(buf, w, cx, cy)
    grain(buf, w, h, 3)
    return w, h, buf


def make_slot(kind):
    """kind 0 normal, 1 selected, 2 disabled."""
    w = h = 32
    buf = blank(w, h)
    if kind == 1:
        bevel_rect(buf, w, 0, 0, w, h, GOLD_DK, GOLD, OUTLINE)
        bevel_rect(buf, w, 3, 3, w - 3, h - 3, SLOT, PANEL_HI, PANEL_LO, GOLD)
    elif kind == 2:
        bevel_rect(buf, w, 0, 0, w, h, SLOT_DIS, (70, 70, 78, 255), OUTLINE)
        bevel_rect(buf, w, 3, 3, w - 3, h - 3, (40, 40, 48, 255), OUTLINE, (60, 60, 68, 255))
    else:
        bevel_rect(buf, w, 0, 0, w, h, SLOT_DK, PANEL_HI, PANEL_LO)
        bevel_rect(buf, w, 3, 3, w - 3, h - 3, SLOT, PANEL_HI, PANEL_LO)
    grain(buf, w, h, 7 + kind)
    return buf


def make_slots():
    cells = [make_slot(i) for i in range(3)]
    w, h = 96, 32
    buf = blank(w, h)
    for i, cell in enumerate(cells):
        for y in range(32):
            for x in range(32):
                put(buf, w, i * 32 + x, y, tuple(cell[(y * 32 + x) * 4 : (y * 32 + x) * 4 + 4]))
    return w, h, buf


def arrow_cell(flash):
    w, h = 16, 12
    buf = blank(w, h)
    color = ARROW_FLASH if flash else ARROW
    # Shaft.
    for x in range(1, 10):
        for y in range(4, 8):
            put(buf, w, x, y, color)
    # Head.
    for i in range(6):
        for y in range(1 + i, 11 - i):
            put(buf, w, 9 + i, y, color)
    # Outline accents.
    for x in range(1, 10):
        put(buf, w, x, 3, OUTLINE)
        put(buf, w, x, 8, OUTLINE)
    put(buf, w, 9, 1, OUTLINE)
    put(buf, w, 9, 10, OUTLINE)
    put(buf, w, 14, 5, OUTLINE)
    put(buf, w, 14, 6, OUTLINE)
    return buf


def make_wind():
    """64x24: meter plate (left 40) + idle arrow (40..) + flash arrow (56..)."""
    w, h = 72, 24
    buf = blank(w, h)
    bevel_rect(buf, w, 0, 0, 40, h, METER, METER_BORDER, OUTLINE)
    fill_rect(buf, w, 4, 4, 36, h - 4, (16, 18, 26, 255))
    # Calm dash in center of plate.
    for x in range(16, 24):
        put(buf, w, x, 11, (90, 96, 110, 255))
        put(buf, w, x, 12, (90, 96, 110, 255))
    grain(buf, w, h, 11)

    idle = arrow_cell(False)
    flash = arrow_cell(True)
    for y in range(12):
        for x in range(16):
            c = tuple(idle[(y * 16 + x) * 4 : (y * 16 + x) * 4 + 4])
            if c[3]:
                put(buf, w, 40 + x, 6 + y, c)
            c = tuple(flash[(y * 16 + x) * 4 : (y * 16 + x) * 4 + 4])
            if c[3]:
                put(buf, w, 56 + x, 6 + y, c)
    return w, h, buf


def main():
    w, h, buf = make_panel()
    write_png(ROOT / "ui_panel.png", w, h, buf)

    w, h, buf = make_slots()
    write_png(ROOT / "ui_slot.png", w, h, buf)

    w, h, buf = make_wind()
    write_png(ROOT / "wind.png", w, h, buf)
    print("wrote ui_panel.png, ui_slot.png, wind.png in", ROOT)


if __name__ == "__main__":
    main()
