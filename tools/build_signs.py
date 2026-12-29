"""Draw the resort signs that the asset generator puts on the models.

Usage: python tools/build_signs.py [output directory]

The script needs Pillow and the fonts from build_fonts.py. Run it before generate_assets.py. Each
image has the proportions of its panel, so the letters do not stretch.
"""

import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
FONTS = {
    "slogan": ROOT / "src" / "ui" / "fonts" / "DoomResort-Slogan.ttf",
    "slab": ROOT / "src" / "ui" / "fonts" / "DoomResort-Slab.ttf",
    "enamel": ROOT / "tools" / "resort_assets" / "fonts" / "DoomResort-Enamel.ttf",
}
# The inks are darker than the interface inks, because the light on the snow makes them pale.
RED = "#8e0b13"
YELLOW = "#e39c06"
CREAM = "#dccfae"
BLUE = "#123a6e"
INK = "#17140f"
# Draw large and reduce once. This gives clean edges.
OVERSAMPLE = 4


class Sign:
    def __init__(self, width: int, height: int, ground: str) -> None:
        self.size = (width, height)
        self.image = Image.new("RGB", (width * OVERSAMPLE, height * OVERSAMPLE), ground)
        self.pen = ImageDraw.Draw(self.image)

    def rect(self, x0: float, y0: float, x1: float, y1: float, color: str) -> None:
        box = [round(value * OVERSAMPLE) for value in (x0, y0, x1, y1)]
        self.pen.rectangle((box[0], box[1], box[2] - 1, box[3] - 1), fill=color)

    def keyline(self, inset: float, weight: float, color: str) -> None:
        width, height = self.size
        box = [
            round(value * OVERSAMPLE)
            for value in (inset, inset, width - inset, height - inset)
        ]
        self.pen.rectangle(
            (box[0], box[1], box[2] - 1, box[3] - 1),
            outline=color,
            width=round(weight * OVERSAMPLE),
        )

    def line(
        self, text: str, font: str, box: tuple[float, float, float, float], color: str
    ) -> float:
        """Fit one line to the box by its capitals, and return the width that it uses.

        A comma below or a circumflex can go out of the box. The layout leaves space for it.
        """
        x0, y0, x1, y1 = (value * OVERSAMPLE for value in box)
        probe = ImageFont.truetype(FONTS[font], 1000)
        top, bottom = probe.getbbox("H", anchor="ls")[1::2]
        size = 1000 * min((y1 - y0) / (bottom - top), (x1 - x0) / probe.getlength(text))
        face = ImageFont.truetype(FONTS[font], size)
        cap = -face.getbbox("H", anchor="ls")[1]
        baseline = (y0 + y1 + cap) / 2
        x = (x0 + x1) / 2
        self.pen.text((x, baseline), text, font=face, fill=color, anchor="ms")
        return face.getlength(text) / OVERSAMPLE

    def save(self, out: Path, name: str) -> None:
        path = out / name
        self.image.resize(self.size, Image.Resampling.LANCZOS).save(path, optimize=True)
        print(f"{name}: {path.stat().st_size} bytes")


def arch(out: Path) -> None:
    """The gate over the piste, 12.2 m x 3.0 m."""
    sign = Sign(1024, 252, CREAM)
    sign.rect(0, 186, 1024, 252, BLUE)
    sign.line("PISCU ROȘU", "slogan", (40, 18, 984, 128), RED)
    sign.line("SERBĂRILE ZĂPEZII 1984", "enamel", (40, 202, 984, 231), CREAM)
    sign.save(out, "sign_arch.png")


def welcome(out: Path) -> None:
    """The roadside billboard, 6.4 m x 3.0 m."""
    sign = Sign(768, 360, RED)
    sign.keyline(14, 8, YELLOW)
    sign.line("PISCU ROȘU", "slogan", (48, 54, 720, 214), YELLOW)
    sign.line("SERBĂRILE ZĂPEZII 1984", "enamel", (48, 262, 720, 306), CREAM)
    sign.save(out, "sign_welcome.png")


def wrong_place_billboard(out: Path) -> None:
    """A rude welcome: "you came to the wrong place"."""
    sign = Sign(768, 360, CREAM)
    sign.keyline(14, 8, RED)
    sign.line("PROST AȚI", "slogan", (48, 48, 720, 178), RED)
    sign.line("NIMERIT", "enamel", (48, 246, 720, 312), INK)
    sign.save(out, "sign_prost.png")


def landing_billboard(out: Path) -> None:
    """The boards after the jumps: "happy landing" in place of "welcome"."""
    sign = Sign(768, 360, BLUE)
    sign.keyline(14, 8, CREAM)
    sign.line("BINE AȚI", "slogan", (48, 48, 720, 178), YELLOW)
    sign.line("ATERIZAT", "enamel", (48, 246, 720, 312), CREAM)
    sign.save(out, "sign_aterizat.png")


def congress_billboard(out: Path) -> None:
    sign = Sign(768, 360, YELLOW)
    sign.rect(0, 272, 768, 360, RED)
    sign.line("CONGRESUL", "slogan", (40, 34, 728, 238), INK)
    sign.line("DE SCHI", "enamel", (40, 294, 728, 338), CREAM)
    sign.save(out, "sign_congres.png")


def palace(out: Path) -> None:
    """The slogan on the palace of sports, 14.0 m x 3.4 m."""
    sign = Sign(1024, 248, RED)
    sign.keyline(12, 7, YELLOW)
    sign.line("CONGRESUL DE SCHI", "slogan", (44, 48, 980, 200), YELLOW)
    sign.save(out, "sign_palat.png")


def kiosk(out: Path) -> None:
    """The food kiosk, 3.50 m x 0.96 m."""
    sign = Sign(768, 210, YELLOW)
    sign.rect(0, 0, 768, 22, RED)
    sign.rect(0, 188, 768, 210, RED)
    sign.line("MICI & VIN FIERT", "slab", (28, 62, 740, 148), INK)
    sign.save(out, "sign_mici.png")


def hotel(out: Path) -> None:
    """The enamel plate on the hotel roof, 6.45 m x 2.65 m."""
    sign = Sign(768, 316, BLUE)
    sign.keyline(10, 6, CREAM)
    sign.line("HOTEL", "enamel", (44, 46, 724, 122), CREAM)
    sign.line("CRĂPAȚI", "enamel", (44, 158, 724, 250), CREAM)
    sign.save(out, "sign_hotel.png")


def town_hall(out: Path) -> None:
    """Blue enamel above the municipal portico, 8 m x 1.5 m."""
    sign = Sign(1024, 192, BLUE)
    sign.keyline(9, 6, CREAM)
    sign.line("PRIMĂRIA", "slab", (50, 49, 974, 149), CREAM)
    sign.save(out, "sign_primaria.png")


if __name__ == "__main__":
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "assets" / "textures"
    out.mkdir(parents=True, exist_ok=True)
    signs = (
        arch,
        welcome,
        wrong_place_billboard,
        landing_billboard,
        congress_billboard,
        palace,
        kiosk,
        hotel,
        town_hall,
    )
    for draw in signs:
        draw(out)
