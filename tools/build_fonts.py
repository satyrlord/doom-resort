"""Build the interface and sign fonts from the variable Archivo and Bevan sources.

Usage: python -I tools/build_fonts.py <Archivo[wdth,wght].ttf> <Bevan-Regular.ttf>

The script needs fontTools. It selects one instance for each type role, keeps the glyphs that
`ui::type_face::has_glyph` permits, and gives all digits of a font the same width.
"""

import argparse
from pathlib import Path

from fontTools.subset import Options, Subsetter
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

ROOT = Path(__file__).resolve().parent.parent
INTERFACE = ROOT / "src" / "ui" / "fonts"
SIGNS = ROOT / "tools" / "resort_assets" / "fonts"
GLYPHS = {
    *range(0x20, 0x7F),
    *range(0xA0, 0x149),
    *range(0x14A, 0x17F),
    *range(0x218, 0x21C),
    *map(ord, "–—‘’“”„…"),
}


def build(
    source: str, out: Path, name: str, axes: dict[str, float], space: float = 1.0
) -> None:
    font = TTFont(source)
    if axes:
        font = instantiateVariableFont(font, axes)
    missing = GLYPHS - font.getBestCmap().keys()
    if missing:
        raise SystemExit(f"{name}: missing {[hex(code) for code in sorted(missing)]}")
    options = Options(hinting=False, layout_features=["kern", "mark", "ccmp"])
    options.name_IDs = [0, 1, 2, 3, 4, 5, 6, 13, 14]
    subsetter = Subsetter(options)
    subsetter.populate(unicodes=GLYPHS)
    subsetter.subset(font)
    # Changing numbers must not move. Center each digit in the width of the widest digit.
    digits = [font.getBestCmap()[ord(char)] for char in "0123456789"]
    width = max(font["hmtx"][glyph][0] for glyph in digits)
    for glyph in digits:
        advance, bearing = font["hmtx"][glyph]
        shift = (width - advance) // 2
        font["glyf"][glyph].coordinates.translate((shift, 0))
        font["glyf"][glyph].recalcBounds(font["glyf"])
        font["hmtx"][glyph] = (width, bearing + shift)
    # The word space of the condensed instance is too narrow for capitals.
    for code in (0x20, 0xA0):
        advance, bearing = font["hmtx"][font.getBestCmap()[code]]
        font["hmtx"][font.getBestCmap()[code]] = (round(advance * space), bearing)
    # Give each instance its own family. The renderer selects a font by family name.
    for record in font["name"].names:
        if record.nameID in (1, 4):
            record.string = f"Doom Resort {name}"
        elif record.nameID == 2:
            record.string = "Regular"
        elif record.nameID in (3, 6):
            record.string = f"DoomResort-{name}"
    font["OS/2"].usWeightClass = 400
    font["OS/2"].usWidthClass = 5
    out.mkdir(parents=True, exist_ok=True)
    path = out / f"DoomResort-{name}.ttf"
    font.save(path)
    print(f"{path.name}: {path.stat().st_size} bytes")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("archivo", help="path to Archivo[wdth,wght].ttf")
    parser.add_argument("bevan", help="path to Bevan-Regular.ttf")
    args = parser.parse_args()
    build(args.archivo, INTERFACE, "Slogan", {"wdth": 62, "wght": 850}, space=1.5)
    build(args.archivo, INTERFACE, "Text", {"wdth": 90, "wght": 600})
    build(args.archivo, SIGNS, "Enamel", {"wdth": 125, "wght": 900})
    build(args.bevan, INTERFACE, "Slab", {})
