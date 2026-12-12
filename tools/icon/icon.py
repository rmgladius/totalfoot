"""TotalFoot's icon and logo: a blue shield with a golden border, a white T and a ball at its foot.

Writes crates/app/assets/icon.svg (the full art), icon.png (256 px, the window's icon), icon.ico
(16 to 256 px for the Windows executable; up to 40 px a simpler art, with a thicker border and a
bigger ball, so it still reads in the taskbar) and logo.png (the shield and the name "TOTALFOOT"
for the opening screen, in Barlow Condensed ExtraBold Italic, fonts/OFL.txt). Needs cairosvg and
Pillow:

    python3 tools/icon/icon.py
"""
import io
import math
from pathlib import Path

import cairosvg
from PIL import Image

ASSETS = Path(__file__).resolve().parents[2] / "crates" / "app" / "assets"
PHI = (1 + 5 ** 0.5) / 2


def norm(v):
    l = math.sqrt(sum(c * c for c in v)); return tuple(c / l for c in v)

def icosa():
    vs = []
    for a in (-1, 1):
        for b in (-PHI, PHI):
            vs += [(0, a, b), (a, b, 0), (b, 0, a)]
    vs = [norm(v) for v in vs]
    d = lambda p, q: math.dist(p, q)
    edge = min(d(vs[0], v) for v in vs[1:])
    nb = {i: [j for j in range(12) if j != i and abs(d(vs[i], vs[j]) - edge) < 1e-6] for i in range(12)}
    faces = set()
    for i in range(12):
        for j in nb[i]:
            for k in nb[i]:
                if k in nb[j]: faces.add(tuple(sorted((i, j, k))))
    return vs, nb, sorted(faces)

def rot(v, ax, ay, az):
    x, y, z = v
    c, s = math.cos(ax), math.sin(ax); y, z = y * c - z * s, y * s + z * c
    c, s = math.cos(ay), math.sin(ay); x, z = x * c + z * s, -x * s + z * c
    c, s = math.cos(az), math.sin(az); x, y = x * c - y * s, x * s + y * c
    return (x, y, z)

def lerp(a, b, t): return tuple(a[i] + (b[i] - a[i]) * t for i in range(3))

def ball(cx, cy, R, ink="#141b2b", seam=None, uid="b"):
    """A football: a truncated icosahedron on a sphere, a pentagon facing the viewer."""
    vs, nb, faces = icosa()
    # turn a pentagon (an icosahedron vertex) to the viewer, slightly tilted
    v0 = vs[0]
    ax = math.atan2(v0[1], v0[2]); r1 = rot(v0, -ax, 0, 0)
    ay = math.atan2(r1[0], r1[2])
    tilt = lambda p: rot(rot(rot(p, -ax, 0, 0), 0, -ay, 0), 0.22, -0.30, 0.18)
    def proj(p):
        p = tilt(norm(p)); return (cx + p[0] * R, cy - p[1] * R, p[2])
    def curve(pts):
        out = []
        for i in range(len(pts)):
            a, b = pts[i], pts[(i + 1) % len(pts)]
            for s in range(10): out.append(proj(lerp(a, b, s / 10)))
        return out
    parts = [f'<defs><clipPath id="{uid}c"><circle cx="{cx}" cy="{cy}" r="{R}"/></clipPath>'
             f'<radialGradient id="{uid}g" cx="0.36" cy="0.30" r="0.85"><stop offset="0" stop-color="#ffffff"/>'
             f'<stop offset="0.55" stop-color="#eef1f6"/><stop offset="1" stop-color="#a9b4c8"/></radialGradient>'
             f'<radialGradient id="{uid}s" cx="0.36" cy="0.30" r="0.9"><stop offset="0.45" stop-color="#000" stop-opacity="0"/>'
             f'<stop offset="1" stop-color="#0b111e" stop-opacity="0.45"/></radialGradient></defs>',
             f'<circle cx="{cx}" cy="{cy}" r="{R}" fill="url(#{uid}g)"/>', f'<g clip-path="url(#{uid}c)">']
    # hexagons: only the seams
    for f in faces:
        A, B, C = (vs[i] for i in f)
        hexa = [lerp(A, B, 1/3), lerp(A, B, 2/3), lerp(B, C, 1/3), lerp(B, C, 2/3), lerp(C, A, 1/3), lerp(C, A, 2/3)]
        pts = curve(hexa)
        if sum(p[2] for p in pts) / len(pts) < -0.15: continue
        d = "M" + " L".join(f"{x:.2f},{y:.2f}" for x, y, z in pts) + " Z"
        parts.append(f'<path d="{d}" fill="none" stroke="{seam or ink}" stroke-width="{R*0.035:.2f}" stroke-linejoin="round" opacity="0.75"/>')
    # the black pentagons
    for i in range(12):
        V = vs[i]
        ring = [lerp(V, vs[j], 1/3) for j in nb[i]]
        # in order around the vertex
        cen = norm(V)
        ref = norm(tuple(ring[0][k] - V[k] for k in range(3)))
        def ang(p):
            w = tuple(p[k] - V[k] for k in range(3))
            cr = (ref[1]*w[2]-ref[2]*w[1], ref[2]*w[0]-ref[0]*w[2], ref[0]*w[1]-ref[1]*w[0])
            return math.atan2(sum(cr[k]*cen[k] for k in range(3)), sum(ref[k]*w[k] for k in range(3)))
        ring.sort(key=ang)
        pts = curve(ring)
        if sum(p[2] for p in pts) / len(pts) < -0.2: continue
        d = "M" + " L".join(f"{x:.2f},{y:.2f}" for x, y, z in pts) + " Z"
        parts.append(f'<path d="{d}" fill="{ink}" stroke="{ink}" stroke-width="{R*0.03:.2f}" stroke-linejoin="round"/>')
    parts.append('</g>')
    parts.append(f'<circle cx="{cx}" cy="{cy}" r="{R}" fill="url(#{uid}s)"/>')
    parts.append(f'<circle cx="{cx}" cy="{cy}" r="{R - R*0.02:.2f}" fill="none" stroke="#0b111e" stroke-opacity="0.55" stroke-width="{R*0.04:.2f}"/>')
    return "".join(parts)

def star(cx, cy, r, fill="#f5c542", edge="#a8761a", sw=4):
    pts = []
    for k in range(10):
        a = -math.pi / 2 + k * math.pi / 5
        rr = r if k % 2 == 0 else r * 0.45
        pts.append(f"{cx + rr*math.cos(a):.2f},{cy + rr*math.sin(a):.2f}")
    return (f'<polygon points="{" ".join(pts)}" fill="{fill}" stroke="{edge}" stroke-width="{sw}" stroke-linejoin="round"/>')

def svg(body):
    return f'<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256" viewBox="0 0 256 256">{body}</svg>'


def shield(small=False):
    path = "M128,14 C160,26 196,30 226,28 L226,118 C226,178 186,218 128,244 C70,218 30,178 30,118 L30,28 C60,30 96,26 128,14 Z"
    body = ('<defs><linearGradient id="sh" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2b6cc4"/>'
            '<stop offset="1" stop-color="#0d2550"/></linearGradient>'
            '<linearGradient id="gd" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#ffe08a"/>'
            '<stop offset="0.5" stop-color="#f5c542"/><stop offset="1" stop-color="#b9831d"/></linearGradient></defs>'
            f'<path d="{path}" fill="url(#sh)"/>')
    if not small:
        # a soft shine on the left half
        body += '<path d="M30,28 C60,30 96,26 128,14 L128,244 C70,218 30,178 30,118 Z" fill="#ffffff" opacity="0.07"/>'
    # the T, a little wider in the small art
    w = 1.12 if small else 1.0
    body += (f'<g transform="translate(128 0) scale({w} 1) translate(-128 0)">'
             '<path d="M62,60 L194,60 L194,98 L148,98 L148,150 L108,150 L108,98 L62,98 Z" fill="#ffffff"/></g>')
    body += f'<path d="{path}" fill="none" stroke="url(#gd)" stroke-width="{24 if small else 12}" stroke-linejoin="round"/>'
    body += ball(128, 180 if small else 182, 50 if small else 44, uid="b")
    return svg(body)


# the sidebar's 38 points and the menu's 64, at 100% to 200% of the screen's scale
LOGO_HEIGHTS = [38, 48, 57, 64, 67, 76, 80, 96, 112, 128]


def logo(height=192):
    """The shield and the name side by side, on a transparent ground."""
    from PIL import ImageDraw, ImageFont
    font = ImageFont.truetype(str(Path(__file__).resolve().parent / "fonts" / "BarlowCondensed-ExtraBoldItalic.ttf"), int(height * 0.72))
    a, b = "TOTAL", "FOOT"
    a_w = font.getbbox(a)[2]
    word = Image.new("RGBA", (a_w + font.getbbox(b)[2] + 40, height * 2), (0, 0, 0, 0))
    d = ImageDraw.Draw(word)
    d.text((0, 0), a, font=font, fill=(255, 255, 255))
    # the same small gap between the words at any height (4 px at 192)
    d.text((a_w + max(1, round(height * 4 / 192)), 0), b, font=font, fill=(245, 197, 66))
    word = word.crop(word.getbbox())
    icon = render(shield(), height)
    gap = int(height * 0.12)
    img = Image.new("RGBA", (icon.width + gap + word.width, height), (0, 0, 0, 0))
    img.alpha_composite(icon, (0, 0))
    img.alpha_composite(word, (icon.width + gap, (height - word.height) // 2))
    return img


def render(s, size):
    return Image.open(io.BytesIO(cairosvg.svg2png(bytestring=s.encode(), output_width=size, output_height=size))).convert("RGBA")


def main():
    big = shield()
    mid = shield(True)
    small = shield(True)
    (ASSETS / "icon.svg").write_text(big)
    render(big, 256).save(ASSETS / "icon.png")
    art = {16: small, 20: small, 24: small, 32: mid, 40: mid, 48: big, 64: big, 128: big, 256: big}
    images = [render(art[s], s) for s in art]
    images[-1].save(ASSETS / "icon.ico", sizes=[(s, s) for s in art], append_images=images[:-1])
    logo().save(ASSETS / "logo.png")
    # drawn at the size the screen shows it, so the GPU never shrinks it (menu::logo picks one)
    (ASSETS / "logo").mkdir(exist_ok=True)
    for height in LOGO_HEIGHTS:
        logo(height).save(ASSETS / "logo" / f"logo-{height}.png", optimize=True)


if __name__ == "__main__":
    main()
