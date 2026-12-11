"""The national teams' crests in high resolution: the game's round flags (`aflags/<id>.png`, 20 px)
drawn again from the flag-icons set (https://github.com/lipis/flag-icons, MIT) as glossy balls of
128 px, into crates/app/assets/flags.zip (`<id>.png`). A country without a flag here keeps the
game's (Chinese Taipei plays under its own flag, not in the set).

    npm pack flag-icons && tar -xzf flag-icons-*.tgz
    python3 tools/flags/flags.py <the package folder>

Needs cairosvg, Pillow and numpy.
"""
import io
import sys
import zipfile
from pathlib import Path

import cairosvg
import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
SIZE = 128
BIG = SIZE * 4

# the game's country id (crates/model/src/countries.rs) and its flag in the set
ISO = {
    0: "af", 1: "za", 2: "al", 3: "de", 4: "ad", 5: "ao", 6: "ai", 7: "ag", 8: "cw", 9: "sa",
    10: "dz", 11: "ar", 12: "am", 13: "aw", 14: "au", 15: "at", 16: "az", 17: "bs", 18: "bh", 19: "bd",
    20: "bb", 21: "be", 22: "bz", 23: "bj", 24: "bm", 25: "by", 26: "bo", 27: "ba", 28: "bw", 29: "br",
    30: "bn", 31: "bg", 32: "bf", 33: "bi", 34: "bt", 35: "cv", 36: "cm", 37: "kh", 38: "ca", 39: "qa",
    40: "kz", 41: "td", 42: "cl", 43: "cn", 44: "cy", 45: "tl", 46: "co", 47: "cg", 48: "kp", 49: "kr",
    50: "ci", 51: "cr", 52: "hr", 53: "cu", 54: "dk", 55: "dj", 56: "dm", 57: "eg", 58: "sv", 59: "ae",
    60: "ec", 61: "er", 62: "gb-sct", 63: "sk", 64: "si", 65: "es", 66: "ee", 67: "et", 68: "us", 69: "fj",
    70: "fi", 71: "ph", 72: "fr", 73: "ga", 74: "gm", 75: "gh", 76: "ge", 77: "gd", 78: "gr", 79: "gt",
    80: "gy", 81: "gn", 82: "gw", 83: "gq", 84: "ht", 85: "nl", 86: "hn", 87: "hk", 88: "hu", 89: "ye",
    90: "ky", 91: "ck", 92: "fo", 93: "sb", 94: "vg", 95: "in", 96: "id", 97: "gb-eng", 98: "ir", 99: "iq",
    100: "ie", 101: "gb-nir", 102: "is", 103: "il", 104: "it", 105: "me", 106: "jm", 107: "jp", 108: "jo", 109: "ke",
    110: "xk", 111: "kw", 112: "la", 113: "ls", 114: "lv", 115: "lb", 116: "ly", 117: "lr", 118: "li", 119: "lt",
    120: "lu", 121: "mo", 122: "mk", 123: "mg", 124: "my", 125: "mw", 126: "mv", 127: "ml", 128: "mt", 129: "ma",
    130: "mr", 131: "mx", 132: "mm", 133: "mz", 134: "md", 135: "mc", 136: "mn", 137: "na", 138: "np", 139: "ni",
    140: "ne", 141: "ng", 142: "no", 143: "nz", 144: "om", 145: "gb-wls", 146: "ps", 147: "pa", 148: "pg", 149: "pk",
    150: "py", 151: "pe", 152: "pl", 153: "pr", 154: "pt", 155: "kg", 156: "cf", 157: "cd", 158: "do", 159: "cz",
    160: "ro", 161: "rw", 162: "ru", 163: "ws", 164: "sm", 165: "lc", 166: "kn", 167: "st", 168: "vc", 169: "sn",
    170: "sl", 171: "rs", 172: "sc", 173: "sg", 174: "sy", 175: "so", 176: "lk", 177: "sz", 178: "sd", 179: "se",
    180: "ch", 181: "sr", 182: "tj", 183: "th", 184: "pf", 186: "tz", 187: "tg", 188: "to", 189: "tt",
    190: "tn", 191: "tm", 192: "tr", 193: "ua", 194: "ug", 195: "uy", 196: "uz", 197: "vu", 198: "ve", 199: "vn",
    200: "zm", 201: "zw", 202: "km", 203: "fm", 204: "mh", 205: "mu", 206: "nr", 207: "pw", 208: "ki", 209: "ss",
    210: "tv", 211: "vi", 212: "ms", 213: "tc", 214: "as", 215: "nc", 216: "gi", 217: "gp", 218: "gu", 219: "mq",
    220: "gf", 221: "bq", 222: "mf", 223: "sx",
}


def shading():
    """The ball's light, as the game's flags have it: a shine on the top, the bottom in shadow
    and a dark rim. Returns the circle's mask and the light (RGBA over the flag), at BIG."""
    y, x = np.mgrid[0:BIG, 0:BIG].astype(np.float64)
    c = (BIG - 1) / 2
    r = np.hypot(x - c, y - c) / (BIG / 2)
    mask = np.clip((1.0 - r) * BIG / 2, 0, 1)
    light = np.zeros((BIG, BIG, 4))
    # the shadow toward the edge and the bottom
    edge = np.clip((r - 0.55) / 0.45, 0, 1) ** 2 * 0.45
    bottom = np.clip((y - c) / c, 0, 1) ** 1.5 * 0.25
    dark = np.clip(edge + bottom, 0, 0.6)
    # the shine: an ellipse on the top half, strongest at its top
    ex, ey = (x - c) / (BIG * 0.40), (y - BIG * 0.30) / (BIG * 0.24)
    inside = np.clip(1.0 - np.hypot(ex, ey), 0, 1)
    shine = np.clip(inside * 3, 0, 1) * np.clip(1.0 - (y - BIG * 0.06) / (BIG * 0.5), 0, 1) * 0.42
    # the rim
    rim = np.clip(1.0 - np.abs(r - 0.985) / 0.02, 0, 1) * 0.55
    alpha_dark = np.clip(dark + rim, 0, 0.8)
    # one layer: white where it shines, black where it is dark
    a = np.clip(shine + alpha_dark, 0, 0.85)
    white = np.where(a > 0, shine / np.maximum(a, 1e-9), 0)
    light[..., 0] = light[..., 1] = light[..., 2] = white * 255
    light[..., 3] = a * 255
    return mask, light.astype(np.uint8)


def ball(svg, mask, light):
    png = cairosvg.svg2png(bytestring=svg, output_width=BIG, output_height=BIG)
    flag = Image.open(io.BytesIO(png)).convert("RGBA")
    flag.alpha_composite(Image.fromarray(light, "RGBA"))
    a = np.array(flag)
    a[..., 3] = (a[..., 3] * mask).astype(np.uint8)
    return Image.fromarray(a, "RGBA").resize((SIZE, SIZE), Image.LANCZOS)


def main():
    package = Path(sys.argv[1])
    mask, light = shading()
    out = ROOT / "crates" / "app" / "assets" / "flags.zip"
    missing = []
    with zipfile.ZipFile(out, "w", zipfile.ZIP_STORED) as z:
        for game_id, code in sorted(ISO.items()):
            svg = package / "flags" / "1x1" / f"{code}.svg"
            if not svg.exists():
                missing.append(code)
                continue
            buf = io.BytesIO()
            ball(svg.read_bytes(), mask, light).save(buf, "PNG", optimize=True)
            z.writestr(f"{game_id}.png", buf.getvalue())
    (ROOT / "crates" / "app" / "assets" / "flags-LICENSE-MIT.txt").write_text((package / "LICENSE").read_text())
    print(f"{len(ISO) - len(missing)} flags, {out.stat().st_size // 1024} KiB; missing: {missing}")


if __name__ == "__main__":
    main()
