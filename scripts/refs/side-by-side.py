#!/usr/bin/env python3
"""Compose v1 reference vs Rune snap side by side for visual judging.

Grope's bar is visual, not just a parity %: the Rune snap must
look like v1. This stacks ref (left) and new (right) at native
1280x820, light row over dark row, with labels, so layout,
type, colour and icon drift can be judged by eye in one image.

Usage:
  side-by-side.py REF_LIGHT REF_DARK NEW_LIGHT NEW_DARK OUT.png
Needs Pillow (pip install pillow); judging aid only, not CI.
"""

import sys

from PIL import Image, ImageDraw

LABEL_H = 28


def labelled(path, label):
    img = Image.open(path).convert("RGB")
    out = Image.new("RGB", (img.width, img.height + LABEL_H), (24, 24, 24))
    out.paste(img, (0, LABEL_H))
    ImageDraw.Draw(out).text((10, 7), label, fill=(240, 240, 240))
    return out


def main():
    if len(sys.argv) != 6:
        sys.exit(__doc__)
    ref_l, ref_d, new_l, new_d, out_path = sys.argv[1:]
    cells = [
        labelled(ref_l, "v1 b482d8f reference - light"),
        labelled(new_l, "koko-rune - light"),
        labelled(ref_d, "v1 b482d8f reference - dark"),
        labelled(new_d, "koko-rune - dark"),
    ]
    w = cells[0].width + cells[1].width
    h = cells[0].height + cells[2].height
    sheet = Image.new("RGB", (w, h), (24, 24, 24))
    sheet.paste(cells[0], (0, 0))
    sheet.paste(cells[1], (cells[0].width, 0))
    sheet.paste(cells[2], (0, cells[0].height))
    sheet.paste(cells[3], (cells[0].width, cells[0].height))
    sheet.save(out_path)
    print(f"wrote {out_path} {sheet.width}x{sheet.height}")


if __name__ == "__main__":
    main()
