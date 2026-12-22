#!/usr/bin/env python3
"""Δ8/255 parity score: % pixels within 8 per channel.

Usage: compare.py REF NEW [--region X0,Y0,X1,Y1]
Whole frame by default; --region scores a surface crop
(e.g. transcript content 308,46,1272,812, since the
koko-v2 transcript refs predate the b482d8f shell).
Needs Pillow; judging aid only, not CI.
"""

import sys

from PIL import Image


def score(ref, new, region=None):
    a = Image.open(ref).convert("RGB")
    b = Image.open(new).convert("RGB")
    if region:
        a, b = a.crop(region), b.crop(region)
    if a.size != b.size:
        sys.exit(f"size mismatch {a.size} vs {b.size}")
    pa, pb = list(a.getdata()), list(b.getdata())
    ok = sum(
        1
        for x, y in zip(pa, pb)
        if abs(x[0] - y[0]) <= 8 and abs(x[1] - y[1]) <= 8 and abs(x[2] - y[2]) <= 8
    )
    return 100.0 * ok / len(pa)


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    region = None
    for a in sys.argv[1:]:
        if a.startswith("--region="):
            region = tuple(int(v) for v in a.split("=", 1)[1].split(","))
    if len(args) != 2:
        sys.exit(__doc__)
    print(f"{score(args[0], args[1], region):.2f}")


if __name__ == "__main__":
    main()
