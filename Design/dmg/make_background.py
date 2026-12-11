"""Fond de la fenêtre du DMG de LabPanel (660 × 400 points, en 1x et 2x).

Mêmes dimensions et même placement que ceux de Flux et Vestora : icône de l'app centrée en (180, 200),
raccourci Applications en (480, 200), flèche entre les deux.

Couleurs de l'icône actuelle (palette « ardoise » de Design/icon/make_icon.py) : fond clair gris-bleu
pour que les noms des icônes restent lisibles dans le Finder, halos ardoise et bleu des voyants,
maison aux baies de serveurs en filigrane.

    python3 Design/dmg/make_background.py
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

W, H = 660, 400
HERE = Path(__file__).parent

# Palette « ardoise » de l'icône
SLATE = (31, 45, 61)      # #1F2D3D, haut du fond de l'icône
SLATE_DARK = (11, 18, 27)  # #0B121B, bas du fond de l'icône
STEEL = (159, 177, 196)   # #9FB1C4, bas du dégradé de la maison
LED = (90, 169, 230)      # #5AA9E6, voyants
INK = (21, 32, 44)        # #15202C, texte

FONTS = [
    "/System/Library/Fonts/SFNSRounded.ttf",
    "/System/Library/Fonts/SFNS.ttf",
    "/usr/share/fonts/truetype/google-fonts/Poppins-Bold.ttf",
]


def lerp(a, b, t):
    return tuple(round(x + (y - x) * t) for x, y in zip(a, b))


def glow(size, center, radius, color, alpha):
    layer = Image.new("RGBA", size, color + (0,))
    mask = Image.new("L", size, 0)
    ImageDraw.Draw(mask).ellipse(
        [center[0] - radius, center[1] - radius, center[0] + radius, center[1] + radius], fill=alpha
    )
    layer.putalpha(mask.filter(ImageFilter.GaussianBlur(radius * 0.6)))
    return layer


def house_motif(size, s):
    """La maison de l'icône (toit, cheminée, murs, trois baies et leurs voyants), en filigrane en haut à droite."""
    layer = Image.new("RGBA", size, (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    # Repère : l'icône dessine sa maison dans un carré de 1024 ; on la réduit à environ 96 points de large.
    ox, oy, k = 534, 28, 0.24

    def p(x, y):
        return ((ox + (x - 300) * k) * s, (oy + (y - 300) * k) * s)

    line = SLATE + (34,)
    w = max(2, round(46 * k * s))
    # Toit
    d.line([p(300, 478), p(512, 306), p(724, 478)], fill=line, width=round(54 * k * s), joint="curve")
    for x, y in ((300, 478), (512, 306), (724, 478)):
        cx, cy = p(x, y)
        r = 27 * k * s
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=line)
    # Cheminée
    d.rounded_rectangle([*p(636, 330), *p(682, 410)], radius=10 * k * s, fill=line)
    # Murs (sans le haut, caché par le toit dans l'icône)
    d.line([p(356, 470), p(356, 676)], fill=line, width=w)
    d.line([p(668, 470), p(668, 676)], fill=line, width=w)
    d.rounded_rectangle([*p(356 - 23, 676 - 23), *p(668 + 23, 710 + 23)], radius=34 * k * s, outline=line, width=w)
    # Baies de serveurs et voyants
    for y in (480, 552, 624):
        d.rounded_rectangle([*p(414, y), *p(610, y + 54)], radius=13 * k * s, fill=SLATE + (28,))
        cx, cy = p(586, y + 27)
        r = 8.5 * k * s * 1.4
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=LED + (120,))
    return layer


def render(scale):
    s = scale * 2  # suréchantillonnage, réduit à la fin
    size = (W * s, H * s)
    top, bottom = (246, 248, 251), (232, 237, 243)
    img = Image.new("RGBA", size)
    draw = ImageDraw.Draw(img)
    for y in range(size[1]):
        draw.line([(0, y), (size[0], y)], fill=lerp(top, bottom, y / size[1]) + (255,))

    img.alpha_composite(glow(size, (int(0.06 * size[0]), int(0.96 * size[1])), 220 * s, SLATE, 40))
    img.alpha_composite(glow(size, (int(0.96 * size[0]), int(0.04 * size[1])), 220 * s, LED, 46))

    img.alpha_composite(house_motif(size, s))

    # Nom en haut
    font = next((ImageFont.truetype(f, 30 * s) for f in FONTS if Path(f).exists()), ImageFont.load_default())
    draw = ImageDraw.Draw(img)
    draw.text((W * s / 2, 58 * s), "LabPanel", font=font, fill=INK + (255,), anchor="ms")

    # Flèche de l'app vers Applications : courbe de Bézier quadratique, du bleu des voyants à l'ardoise
    p0, p1, p2 = (262, 200), (330, 172), (398, 200)
    pts = []
    for k in range(121):
        t = k / 120
        x = (1 - t) ** 2 * p0[0] + 2 * (1 - t) * t * p1[0] + t * t * p2[0]
        y = (1 - t) ** 2 * p0[1] + 2 * (1 - t) * t * p1[1] + t * t * p2[1]
        pts.append((x * s, y * s, t))
    r = 3 * s
    for x, y, t in pts:
        draw.ellipse([x - r, y - r, x + r, y + r], fill=lerp(LED, SLATE, t) + (255,))
    for a, b in [((385.8, 184.2), (398, 200)), ((398, 200), (378.2, 202.7))]:
        n = 40
        for k in range(n + 1):
            t = k / n
            x = (a[0] + (b[0] - a[0]) * t) * s
            y = (a[1] + (b[1] - a[1]) * t) * s
            draw.ellipse([x - r, y - r, x + r, y + r], fill=SLATE + (255,))

    final = img.resize((W * scale, H * scale), Image.LANCZOS).convert("RGB")
    name = "background.png" if scale == 1 else f"background@{scale}x.png"
    final.save(HERE / name, dpi=(72 * scale, 72 * scale))


if __name__ == "__main__":
    render(1)
    render(2)
