#!/usr/bin/env python3
"""Deterministic poster preview generator for herdr-opendeck (Herdr mod + OpenDeck plugin).

Uses only the Python 3 standard library (no Pillow / external deps), matching the
crisp 1040x640 pixel-poster aesthetic used across Herdr community mods (herdr-common).

Run: python3 tools/build-preview.py
"""
import argparse
from pathlib import Path
import struct
import xml.etree.ElementTree as ET
import zlib

ROOT = Path(__file__).resolve().parents[1]
SPRITES_DIR = ROOT / "herdr-mod/mods/opendeck-bridge/sprites"
DEFAULT_OUTPUTS = [
    ROOT / "preview.png",
    ROOT / "herdr-mod/preview.png",
]

# Bitmap 5px-tall font (shared proportions with Herdr community mod posters)
FONT = {
    "A": "010/101/111/101/101", "B": "110/101/110/101/110", "C": "011/100/100/100/011",
    "D": "110/101/101/101/110", "E": "111/100/110/100/111", "F": "111/100/110/100/100",
    "G": "011/100/101/101/011", "H": "101/101/111/101/101", "I": "111/010/010/010/111",
    "J": "001/001/001/101/010", "K": "101/101/110/101/101", "L": "100/100/100/100/111",
    "M": "10001/11011/10101/10001/10001", "N": "1001/1101/1011/1001/1001",
    "O": "010/101/101/101/010", "P": "110/101/110/100/100", "Q": "010/101/101/111/011",
    "R": "110/101/110/101/101", "S": "011/100/010/001/110", "T": "111/010/010/010/010",
    "U": "101/101/101/101/111", "V": "101/101/101/101/010", "W": "10001/10001/10101/10101/01010",
    "X": "101/101/010/101/101", "Y": "101/101/010/010/010", "Z": "111/001/010/100/111",
    "0": "010/101/101/101/010", "1": "010/110/010/010/111", "2": "110/001/010/100/111",
    "3": "110/001/010/001/110", "4": "101/101/111/001/001", "5": "111/100/110/001/110",
    "6": "011/100/111/101/111", "7": "111/001/010/010/010", "8": "111/101/111/101/111",
    "9": "111/101/111/001/110", "-": "000/000/111/000/000", ".": "0/0/0/0/1",
    ":": "0/1/0/1/0", "/": "001/001/010/100/100", "+": "000/010/111/010/000",
    "!": "1/1/1/0/1", "<": "001/010/100/010/001", ">": "100/010/001/010/100",
    "^": "010/101/000/000/000", " ": "00/00/00/00/00",
}

# Palette (Herdr dark chrome + OpenDeck sky/cyan + semantic status accents)
BG = "#0b111c"
BG_ALT = "#0f1726"
CHROME = "#141b2a"
SURFACE = "#101622"
RAISED = "#1b2435"
KEY_BG = "#121928"
SELECTED = "#1d2a42"
ALERT_BG = "#2b1923"
BORDER = "#2a354b"
BORDER_HI = "#3b4b68"
TEXT = "#e6edf7"
MUTED = "#93a3ba"
DIM = "#607089"
CYAN = "#38bdf8"
ICE = "#7dd3fc"
GOLD = "#f5b856"
MINT = "#34d399"
CORAL = "#f43f5e"
ORANGE = "#d97757"
PURPLE = "#a78bfa"
METAL_DARK = "#1a2232"
METAL_MID = "#2c374c"
METAL_HI = "#4c5c78"


def hex_rgb(c):
    return (int(c[1:3], 16), int(c[3:5], 16), int(c[5:7], 16))


def blend(c1, c2, t):
    r1, g1, b1 = hex_rgb(c1)
    r2, g2, b2 = hex_rgb(c2)
    return "#{:02x}{:02x}{:02x}".format(
        int(r1 + (r2 - r1) * t),
        int(g1 + (g2 - g1) * t),
        int(b1 + (b2 - b1) * t),
    )


def load_svg_rects(sprite_id):
    path = SPRITES_DIR / f"{sprite_id}.svg"
    if not path.exists():
        return []
    tree = ET.parse(path)
    root = tree.getroot()
    rects = []
    for elem in root:
        tag = elem.tag.split("}")[-1]
        if tag != "rect":
            continue
        x = int(float(elem.attrib.get("x", 0)))
        y = int(float(elem.attrib.get("y", 0)))
        w = int(float(elem.attrib.get("width", 1)))
        h = int(float(elem.attrib.get("height", 1)))
        fill = elem.attrib.get("fill", "")
        if fill.startswith("#") and len(fill) == 7:
            rects.append((x, y, w, h, fill))
    return rects


class Poster:
    def __init__(self, width=520, height=320):
        self.w = width
        self.h = height
        self.px = [[BG] * width for _ in range(height)]

    def set(self, x, y, color):
        if 0 <= x < self.w and 0 <= y < self.h:
            self.px[y][x] = color

    def rect(self, x, y, w, h, color):
        x0, y0 = max(0, x), max(0, y)
        x1, y1 = min(self.w, x + w), min(self.h, y + h)
        for yy in range(y0, y1):
            row = self.px[yy]
            for xx in range(x0, x1):
                row[xx] = color

    def rect_clipped(self, x, y, w, h, color, clip):
        cx0, cy0, cx1, cy1 = clip
        x0 = max(cx0, x)
        y0 = max(cy0, y)
        x1 = min(cx1, x + w)
        y1 = min(cy1, y + h)
        for yy in range(y0, y1):
            if 0 <= yy < self.h:
                row = self.px[yy]
                for xx in range(x0, x1):
                    if 0 <= xx < self.w:
                        row[xx] = color

    def frame(self, x, y, w, h, fill, border, radius=3):
        self.rect(x + radius, y, w - 2 * radius, h, fill)
        self.rect(x, y + radius, w, h - 2 * radius, fill)
        if radius >= 2:
            self.rect(x + 1, y + 1, w - 2, h - 2, fill)
        self.rect(x + radius, y, w - 2 * radius, 1, border)
        self.rect(x + radius, y + h - 1, w - 2 * radius, 1, border)
        self.rect(x, y + radius, 1, h - 2 * radius, border)
        self.rect(x + w - 1, y + radius, 1, h - 2 * radius, border)
        if radius >= 2:
            for cx, cy in (
                (x + 1, y + 1), (x + w - 2, y + 1),
                (x + 1, y + h - 2), (x + w - 2, y + h - 2),
            ):
                self.set(cx, cy, border)

    def circle(self, cx, cy, r, color):
        r2 = r * r - (1 if r >= 4 else 0)
        for dy in range(-r, r + 1):
            for dx in range(-r, r + 1):
                if dx * dx + dy * dy <= r2:
                    self.set(cx + dx, cy + dy, color)

    def ring(self, cx, cy, r_outer, r_inner, color):
        ro2 = r_outer * r_outer
        ri2 = r_inner * r_inner
        for dy in range(-r_outer, r_outer + 1):
            for dx in range(-r_outer, r_outer + 1):
                d2 = dx * dx + dy * dy
                if ri2 <= d2 <= ro2:
                    self.set(cx + dx, cy + dy, color)

    def draw_sprite(self, sprite_id, x, y, scale=2, clip=None):
        rects = load_svg_rects(sprite_id)
        for rx, ry, rw, rh, fill in rects:
            px = x + rx * scale
            py = y + ry * scale
            pw = rw * scale
            ph = rh * scale
            if clip is not None:
                self.rect_clipped(px, py, pw, ph, fill, clip)
            else:
                self.rect(px, py, pw, ph, fill)

    def text_width(self, s, scale=1, gap=1):
        s = s.upper()
        total = 0
        for i, ch in enumerate(s):
            glyph = FONT.get(ch, FONT[" "])
            w = len(glyph.split("/")[0]) * scale
            total += w + (gap * scale if i + 1 < len(s) else 0)
        return total

    def text(self, x, y, s, color, scale=1, gap=1, gradient=None):
        s = s.upper()
        cur_x = x
        for ch in s:
            rows = FONT.get(ch, FONT[" "]).split("/")
            gw = len(rows[0])
            for ry, line in enumerate(rows):
                col = gradient[ry] if gradient else color
                for rx, bit in enumerate(line):
                    if bit == "1":
                        self.rect(cur_x + rx * scale, y + ry * scale, scale, scale, col)
            cur_x += (gw + gap) * scale

    def text_center(self, cx, y, s, color, scale=1, gap=1, gradient=None):
        w = self.text_width(s, scale=scale, gap=gap)
        self.text(cx - w // 2, y, s, color, scale=scale, gap=gap, gradient=gradient)

    def save_png(self, path, scale=2):
        rows = []
        for line in self.px:
            row = b"\x00" + b"".join(bytes(hex_rgb(c)) * scale for c in line)
            for _ in range(scale):
                rows.append(row)
        raw = b"".join(rows)
        w, h = self.w * scale, self.h * scale

        def chunk(kind, data):
            return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)

        out = Path(path)
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_bytes(
            b"\x89PNG\r\n\x1a\n"
            + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw, 9))
            + chunk(b"IEND", b"")
        )


def draw_lcd_key(p, x, y, w, h, *, space, tab, provider_col, status_col, sprite_id, focused=False, alert=False):
    fill = ALERT_BG if alert else (SELECTED if focused else KEY_BG)
    border = status_col
    p.frame(x, y, w, h, fill, border, radius=3)

    # Top row: provider color badge + space name + status dot
    p.frame(x + 4, y + 4, 7, 7, blend(provider_col, BG, 0.55), provider_col, radius=1)
    p.rect(x + 6, y + 6, 3, 3, provider_col)
    p.text(x + 13, y + 5, space, TEXT, scale=1)
    p.circle(x + w - 6, y + 7, 2, status_col)

    # Middle row: live tab title
    p.text_center(x + w // 2, y + 14, tab, MUTED, scale=1)

    # Bottom area: bust-cropped 2x sprite from real mod SVG assets
    clip = (x + 2, y + 21, x + w - 2, y + h - 2)
    sprite_x = x + (w - 32) // 2
    sprite_y = y + 20
    p.draw_sprite(sprite_id, sprite_x, sprite_y, scale=2, clip=clip)


def draw_rotary_dial(p, cx, cy, label, accent):
    p.circle(cx, cy, 14, "#090e17")
    p.circle(cx, cy, 13, METAL_DARK)
    p.ring(cx, cy, 12, 9, METAL_MID)
    p.circle(cx, cy, 8, RAISED)
    # Highlight arc top-left & indicator notch
    p.rect(cx - 5, cy - 7, 5, 1, METAL_HI)
    p.rect(cx - 1, cy - 10, 2, 5, accent)
    p.text_center(cx, cy + 17, label, MUTED, scale=1)


def draw_deck_hardware(p, x, y, w, h):
    # Matte hardware enclosure with subtle top highlight
    p.frame(x, y, w, h, "#111826", BORDER_HI, radius=5)
    p.rect(x + 5, y + 1, w - 10, 1, "#334461")
    p.frame(x + 5, y + 5, w - 10, h - 10, SURFACE, BORDER, radius=4)

    # Hardware header strip
    p.text(x + 11, y + 10, "OPENDECK CONTROLLER", MUTED, scale=1)
    p.frame(x + w - 45, y + 8, 34, 9, "#142622", MINT, radius=2)
    p.circle(x + w - 40, y + 12, 1, MINT)
    p.text(x + w - 35, y + 10, "SYNC", MINT, scale=1)

    # 2x3 LCD key grid (each key 58x50)
    keys = [
        dict(space="APP", tab="AUTH", provider_col=ORANGE, status_col=CYAN, sprite_id="atlas", focused=True),
        dict(space="DECK", tab="UI", provider_col=CYAN, status_col=CORAL, sprite_id="nova", alert=True),
        dict(space="API", tab="SYNC", provider_col=MINT, status_col=MINT, sprite_id="byte"),
        dict(space="CLI", tab="TEST", provider_col=PURPLE, status_col=CYAN, sprite_id="spark"),
        dict(space="DOCS", tab="SPEC", provider_col=ORANGE, status_col=DIM, sprite_id="cipher"),
        dict(space="WEB", tab="FIX", provider_col=GOLD, status_col=MINT, sprite_id="orbit"),
    ]
    kw, kh = 58, 50
    gap_x, gap_y = 6, 6
    gx0 = x + (w - (3 * kw + 2 * gap_x)) // 2
    gy0 = y + 22
    for idx, cfg in enumerate(keys):
        col = idx % 3
        row = idx // 3
        kx = gx0 + col * (kw + gap_x)
        ky = gy0 + row * (kh + gap_y)
        draw_lcd_key(p, kx, ky, kw, kh, **cfg)

    # 3 Bottom physical nav buttons
    ny = gy0 + 2 * kh + gap_y + 7
    bw = kw
    # Prev Page
    p.frame(gx0, ny, bw, 17, RAISED, BORDER, radius=2)
    p.text_center(gx0 + bw // 2, ny + 6, "< PREV", TEXT, scale=1)
    # New Agent / Space
    nx1 = gx0 + bw + gap_x
    p.frame(nx1, ny, bw, 17, "#16263b", CYAN, radius=2)
    p.text_center(nx1 + bw // 2, ny + 6, "+ NEW", CYAN, scale=1)
    # Next Page with off-page alert badge
    nx2 = gx0 + 2 * (bw + gap_x)
    p.frame(nx2, ny, bw, 17, RAISED, CORAL, radius=2)
    p.text(nx2 + 6, ny + 6, "NEXT >", TEXT, scale=1)
    p.frame(nx2 + bw - 16, ny + 3, 13, 11, ALERT_BG, CORAL, radius=2)
    p.text(nx2 + bw - 13, ny + 6, "!1", CORAL, scale=1)

    # 3 Rotary Dials
    dy = ny + 38
    dials = [
        (gx0 + bw // 2, "PAGES", CYAN),
        (nx1 + bw // 2, "AGENTS", GOLD),
        (nx2 + bw // 2, "SCROLL", MINT),
    ]
    for dcx, lbl, acc in dials:
        draw_rotary_dial(p, dcx, dy, lbl, acc)


def draw_herdr_bridge_window(p, x, y, w, h):
    p.frame(x, y, w, h, SURFACE, BORDER, radius=4)

    # Top titlebar
    p.rect(x + 1, y + 1, w - 2, 18, CHROME)
    p.rect(x + 1, y + 19, w - 2, 1, BORDER)
    p.frame(x + 6, y + 5, 10, 10, RAISED, CYAN, radius=1)
    p.rect(x + 8, y + 7, 2, 2, CYAN)
    p.rect(x + 12, y + 7, 2, 2, GOLD)
    p.rect(x + 8, y + 11, 6, 2, MINT)
    p.text(x + 20, y + 7, "HERDR BRIDGE", TEXT, scale=1)
    p.frame(x + w - 38, y + 4, 32, 11, "#132620", MINT, radius=2)
    p.circle(x + w - 33, y + 9, 2, MINT)
    p.text(x + w - 28, y + 7, "LIVE", MINT, scale=1)

    # Summary & quick spawn row
    sy = y + 24
    p.frame(x + 7, sy, w - 14, 17, RAISED, BORDER, radius=2)
    p.text(x + 12, sy + 6, "6 AGENTS", TEXT, scale=1)
    p.text(x + 54, sy + 6, "1 NEEDS YOU", CORAL, scale=1)
    p.frame(x + w - 47, sy + 3, 36, 11, SELECTED, CYAN, radius=2)
    p.text_center(x + w - 47 + 18, sy + 6, "+ AGENT", CYAN, scale=1)

    # Long-press Context Menu preview card
    my = sy + 22
    p.frame(x + 7, my, w - 14, 60, CHROME, BORDER, radius=3)
    p.text(x + 12, my + 5, "HOLD KEY - CONTEXT MENU", GOLD, scale=1)
    actions = [
        ("< BACK", DIM, SURFACE),
        ("APPROVE", MINT, "#132620"),
        ("STOP ^C", GOLD, "#262013"),
        ("PIN", CYAN, "#132230"),
        ("ZOOM", PURPLE, "#1f1930"),
        ("DELETE!", CORAL, ALERT_BG),
    ]
    cw = (w - 30) // 3
    for i, (lbl, col, bg) in enumerate(actions):
        ax = x + 11 + (i % 3) * (cw + 4)
        ay = my + 15 + (i // 3) * 20
        p.frame(ax, ay, cw, 16, bg, col, radius=2)
        p.text_center(ax + cw // 2, ay + 6, lbl, col, scale=1)

    # Paginated Provider & Space switcher strip
    py = my + 65
    p.frame(x + 7, py, w - 14, 36, CHROME, BORDER, radius=3)
    p.text(x + 12, py + 5, "PAGINATED LAUNCHER", CYAN, scale=1)
    p.text(x + w - 35, py + 5, "P1/5", MUTED, scale=1)
    provs = [
        ("CLAUDE", ORANGE),
        ("AGY", CYAN),
        ("PI", MINT),
        ("CODEX", PURPLE),
    ]
    pw = (w - 32) // 4
    for i, (lbl, col) in enumerate(provs):
        bx = x + 11 + i * (pw + 3)
        p.frame(bx, py + 15, pw, 15, RAISED, col, radius=2)
        p.text_center(bx + pw // 2, py + 20, lbl, TEXT, scale=1)

    # Diagnostics & Crash Log bar
    dy = py + 41
    p.frame(x + 7, dy, w - 14, 24, "#0d1421", BORDER, radius=3)
    p.text(x + 12, dy + 4, "DEBUG: /API/DEBUG", TEXT, scale=1)
    p.text(x + 12, dy + 13, "19 PROVIDERS - CRASH LOG OK", MINT, scale=1)

    # Bottom bridge footer
    fy = y + h - 19
    p.rect(x + 1, fy, w - 2, 1, BORDER)
    p.rect(x + 1, fy + 1, w - 2, 17, CHROME)
    p.text(x + 8, fy + 7, "127.0.0.1:47321", DIM, scale=1)
    p.frame(x + w - 44, fy + 4, 37, 11, SELECTED, CYAN, radius=2)
    p.text_center(x + w - 44 + 19, fy + 7, "DEBUG", CYAN, scale=1)


def build_preview(output_paths):
    p = Poster(520, 320)

    # Background vertical gradient + outer frame
    for y in range(p.h):
        p.rect(0, y, p.w, 1, blend("#0a101b", "#101726", y / (p.h - 1)))

    p.frame(6, 6, p.w - 12, p.h - 12, BG, BORDER, radius=2)
    for y in range(8, p.h - 8):
        p.rect(8, y, p.w - 16, 1, blend("#0b111d", "#111827", y / (p.h - 1)))

    # Corner dot grids (matching Herdr community mod posters)
    for gy in range(14, 70, 4):
        for gx in range(14, 84, 4):
            if gx + gy < 94:
                p.set(gx, gy, "#1c2d48")
                p.set(p.w - 1 - gx, gy, "#2f1e2e")

    # Top corner badges
    p.text(16, 14, "DECK-AGNOSTIC - LIVE SYNC", CYAN, scale=1)
    p.text(p.w - 16 - p.text_width("HERDR MOD + OPENDECK", scale=1), 14, "HERDR MOD + OPENDECK", MINT, scale=1)

    # Big poster title with drop shadow & gradient
    title_grad = [CYAN, ICE, TEXT, "#f7d594", GOLD]
    p.text_center(p.w // 2 + 2, 27 + 2, "OPENDECK BRIDGE", "#060910", scale=4, gap=1)
    p.text_center(p.w // 2, 27, "OPENDECK BRIDGE", TEXT, scale=4, gap=1, gradient=title_grad)

    # 3-segment accent bar under title
    bar_w = 294
    bar_x = p.w // 2 - bar_w // 2
    p.rect(bar_x, 53, bar_w // 3, 2, CYAN)
    p.rect(bar_x + bar_w // 3, 53, bar_w // 3, 2, GOLD)
    p.rect(bar_x + 2 * (bar_w // 3), 53, bar_w - 2 * (bar_w // 3), 2, CORAL)

    # Subtitle
    p.text_center(p.w // 2, 60, "AGENTS - PIXEL HEROES - SPACES - ROTARY DIALS", TEXT, scale=1)

    # Left: Hardware Stream Controller (6 LCD keys + 3 Nav + 3 Dials)
    panel_y = 78
    panel_h = 224
    left_x, left_w = 18, 214
    right_w = 198
    right_x = p.w - 18 - right_w
    draw_deck_hardware(p, left_x, panel_y, left_w, panel_h)
    draw_herdr_bridge_window(p, right_x, panel_y, right_w, panel_h)

    # Center bidirectional bridge node
    mid_x = (left_x + left_w + right_x) // 2
    mid_y = panel_y + panel_h // 2 - 4
    p.circle(mid_x, mid_y, 22, "#141d2e")
    p.circle(mid_x, mid_y, 19, "#1c2840")
    p.circle(mid_x, mid_y, 16, BG_ALT)

    # Bidirectional neon arrows inside center badge
    p.rect(mid_x - 8, mid_y - 4, 14, 2, CYAN)
    p.rect(mid_x + 4, mid_y - 6, 2, 6, CYAN)
    p.rect(mid_x + 6, mid_y - 5, 2, 4, CYAN)
    p.rect(mid_x - 6, mid_y + 3, 14, 2, MINT)
    p.rect(mid_x - 6, mid_y + 1, 2, 6, MINT)
    p.rect(mid_x - 8, mid_y + 2, 2, 4, MINT)

    # Connector rails from left & right panels to center node
    p.rect(left_x + left_w + 3, mid_y - 1, mid_x - 24 - (left_x + left_w + 3), 2, CYAN)
    p.rect(mid_x + 24, mid_y - 1, right_x - 3 - (mid_x + 24), 2, MINT)

    # Captions above & below center node
    p.text_center(mid_x, mid_y - 38, "AUTO-SYNC", CYAN, scale=1)
    p.text_center(mid_x, mid_y - 30, "< 5 MS", GOLD, scale=1)
    p.text_center(mid_x, mid_y + 27, "N PAGES", MINT, scale=1)
    p.text_center(mid_x, mid_y + 35, "10 ACTIONS", CORAL, scale=1)

    for out in output_paths:
        p.save_png(out, scale=2)
        print(f"Wrote {out} ({p.w * 2}x{p.h * 2})")


def main():
    parser = argparse.ArgumentParser(description="Generate deterministic herdr-opendeck preview.png posters")
    parser.add_argument("--output", action="append", help="Output PNG path (may be repeated)")
    args = parser.parse_args()
    outputs = [Path(o) for o in args.output] if args.output else DEFAULT_OUTPUTS
    build_preview(outputs)


if __name__ == "__main__":
    main()
