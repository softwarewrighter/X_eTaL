#!/usr/bin/env -S uv run --no-project --with fonttools python
"""The font comparison: which monospace fonts draw X_eTaL's decorated
display whole, measured from the font files, and shown side by side.

    scripts/fonts.py            # fetch, measure, write everything below
    scripts/fonts.py --measure  # fetch and measure only: print the table

Reads scripts/fonts/fonts.toml (the fonts, each pinned by SHA-256) and
scripts/fonts/sample.xtl (the code shown). Writes:

- pages/fonts/: the comparison page (scripts/fonts/index.html filled in),
  each font beside its license; pick up to four, in your order;
- docs/fonts.md: the measured table (scripts/fonts/fonts.template.md
  filled in);
- images/fonts-complete.png, images/fonts-popular.png: the page captured
  for the README.

The characters measured are every one the decorated display can draw:
the glyph tables of xetal-glyphs, the lambda arguments and the system
quad of xetal-render, and the comment marks, read from their sources so
a new glyph is measured without editing this file. Downloads are cached
in work/fonts/.
"""

import fnmatch
import hashlib
import html
import io
import json
import re
import shutil
import subprocess
import sys
import tomllib
import urllib.request
import zipfile
from pathlib import Path

from fontTools.pens.boundsPen import BoundsPen
from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parent.parent
HERE = ROOT / "scripts" / "fonts"
CACHE = ROOT / "work" / "fonts"
PAGE = ROOT / "pages" / "fonts"
DOC = ROOT / "docs" / "fonts.md"
SOURCES = [
    "components/render/crates/xetal-glyphs/src/lib.rs",
    "components/render/crates/xetal-render/src/lambda.rs",
    "components/render/crates/xetal-render/src/inverse.rs",
    "components/render/crates/xetal-render/src/comments.rs",
]
SUBSCRIPT_DIGITS = "".join(chr(0x2080 + d) for d in range(10))
SUPERSCRIPT_DIGITS = "\u2070\u00b9\u00b2\u00b3\u2074\u2075\u2076\u2077\u2078\u2079"
SHOTS = {
    "fonts-complete.png": (["JuliaMono", "Noto Sans Mono", "DejaVu Sans Mono", "Source Code Pro"], "1600,1190"),
    "fonts-popular.png": (["Fira Code", "JetBrains Mono", "Hasklig", "Hack"], "1600,1190"),
    "fonts-lookalikes.png": (["all"], "1500,760"),
}


def characters():
    """Every non-ASCII character the decorated display draws, in order."""
    seen = []
    for source in SOURCES:
        for code in re.findall(r"\\u\{([0-9a-fA-F]+)\}", (ROOT / source).read_text()):
            c = chr(int(code, 16))
            if c not in seen and not c.isspace():
                seen.append(c)
    # xetal-glyphs computes the subscript digits (U+2080 + d), so they
    # have no literal to read.
    seen += [s for s in SUBSCRIPT_DIGITS if s not in seen]
    return "".join(seen)


def fetch(url, sha256):
    """The bytes at url, from the cache when they are there; fails when
    they do not have the pinned hash."""
    CACHE.mkdir(parents=True, exist_ok=True)
    path = CACHE / hashlib.sha256(url.encode()).hexdigest()[:16]
    if not path.exists():
        with urllib.request.urlopen(url) as reply:
            path.write_bytes(reply.read())
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != sha256:
        sys.exit(f"fonts: {url} does not have its pinned SHA-256 (scripts/fonts/fonts.toml)")
    return data


def files(font):
    """The font's regular face and its license text, as bytes."""
    archive = zipfile.ZipFile(io.BytesIO(fetch(font["url"], font["sha256"])))

    def member(name):
        hits = [n for n in archive.namelist() if fnmatch.fnmatch(n, name) or fnmatch.fnmatch(n, "*/" + name)]
        if not hits:
            sys.exit(f"fonts: {font['name']}: no {name} in {font['url']}")
        return archive.read(min(hits, key=len))

    if "license_member" in font:
        license_text = member(font["license_member"])
    else:
        license_text = fetch(font["license_url"], font["license_sha256"])
    return member(font["member"]), license_text


def measure(face, chars):
    """What the font lacks, how evenly it raises digits, and whether it
    has contextual ligatures."""
    font = TTFont(io.BytesIO(face))
    cmap, glyphs = font.getBestCmap(), font.getGlyphSet()
    tops = []
    for c in SUPERSCRIPT_DIGITS:
        if ord(c) in cmap:
            pen = BoundsPen(glyphs)
            glyphs[cmap[ord(c)]].draw(pen)
            if pen.bounds:
                tops.append(pen.bounds[1])
    spread = (max(tops) - min(tops)) / font["head"].unitsPerEm if len(tops) > 1 else None
    features = set()
    if "GSUB" in font and font["GSUB"].table.FeatureList:
        features = {r.FeatureTag for r in font["GSUB"].table.FeatureList.FeatureRecord}
    return {
        "missing": [c for c in chars if ord(c) not in cmap],
        "underline": underline(font, cmap),
        "spread": spread,
        "ligatures": "calt" in features,
    }


def underline(font, cmap):
    """How the font draws U+0332, the underline of a function's letter:
    "under" when it is a mark (GDEF class 3) or takes no width, so the
    shaper puts it under the letter before it; "beside" when it is an
    ordinary character with a width of its own, which a browser or an
    editor built on one (VS Code) draws after the letter; "missing"."""
    glyph = cmap.get(0x332)
    if glyph is None:
        return "missing"
    classes = font["GDEF"].table.GlyphClassDef if "GDEF" in font else None
    mark = classes is not None and classes.classDefs.get(glyph) == 3
    return "under" if mark or font["hmtx"][glyph][0] == 0 else "beside"


def tier(m):
    """1: draws everything, the underline under its letter; 2: borrows
    a few characters, or draws the underline beside; 3: borrows many."""
    if not m["missing"] and m["underline"] == "under":
        return 1
    return 2 if len(m["missing"]) <= 10 else 3


def table(fonts, chars):
    """The measured table, as markdown (ASCII only)."""
    rows = [
        "| Font | Tier | Has | Underline | Lacks | Raised digits | Code ligatures | License | Build |",
        "| ---- | ---- | --- | --------- | ----- | ------------- | -------------- | ------- | ----- |",
    ]
    for f in fonts:
        m = f["m"]
        lacks = " ".join(f"U+{ord(c):04X}" for c in m["missing"]) or "nothing"
        spread = "n/a" if m["spread"] is None else f"{m['spread'] * 100:.1f}% apart"
        rows.append(
            f"| {f['name']} | {tier(m)} | {len(chars) - len(m['missing'])} of {len(chars)} "
            f"| {m['underline']} | {lacks} | {spread} | {'yes' if m['ligatures'] else 'no'} "
            f"| {f['license']} | {f['build']} |"
        )
    return "\n".join(rows)


def slug(name):
    return re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-")


def page(fonts, chars):
    """pages/fonts/: the page, each font and its license."""
    shutil.rmtree(PAGE, ignore_errors=True)
    (PAGE / "files").mkdir(parents=True)
    subprocess.run([ROOT / "scripts" / "build-all.sh", "--release", "-q"], check=True, stdout=subprocess.DEVNULL)
    xetal = ROOT / "target" / "release" / "xetal"
    sample = HERE / "sample.xtl"
    drawn = subprocess.run([xetal, "render", sample], check=True, capture_output=True, text=True).stdout
    data = {"chars": chars, "typed": sample.read_text(), "drawn": drawn, "fonts": []}
    for f in fonts:
        s = slug(f["name"])
        (PAGE / "files" / f"{s}.ttf").write_bytes(f["face"])
        (PAGE / "files" / f"{s}-LICENSE.txt").write_bytes(f["license_text"])
        m = f["m"]
        data["fonts"].append({
            "name": f["name"], "file": f"files/{s}.ttf", "license": f["license"],
            "licenseFile": f"files/{s}-LICENSE.txt", "build": f["build"], "cdn": f["cdn"],
            "tier": tier(m), "underline": m["underline"], "missing": "".join(m["missing"]), "ligatures": m["ligatures"],
            "spread": m["spread"],
        })
    blob = json.dumps(data, ensure_ascii=True).replace("</", "<\\/")
    text = (HERE / "index.html").read_text().replace("/*DATA*/null", blob)
    (PAGE / "index.html").write_text(text)


def chrome():
    for c in ["/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
              shutil.which("google-chrome"), shutil.which("chromium")]:
        if c and Path(c).exists():
            return c
    return None


def shots():
    """The README's pictures: the page with four fonts chosen."""
    found = chrome()
    if not found:
        print("fonts: no Chrome; pictures skipped")
        return
    for name, (picks, window) in SHOTS.items():
        url = (PAGE / "index.html").as_uri() + "#" + "|".join(picks) + ("" if picks == ["all"] else ";panels")
        subprocess.run(
            [found, "--headless=new", "--no-sandbox", "--disable-gpu", "--hide-scrollbars",
             "--allow-file-access-from-files", "--force-device-scale-factor=2",
             f"--window-size={window}", "--virtual-time-budget=4000",
             f"--screenshot={ROOT / 'images' / name}", url],
            check=True, capture_output=True)
        print(f"images/{name}")


def main():
    chars = characters()
    fonts = tomllib.loads((HERE / "fonts.toml").read_text())["font"]
    for f in fonts:
        f["face"], f["license_text"] = files(f)
        f["m"] = measure(f["face"], chars)
    doc = table(fonts, chars)
    if "--measure" in sys.argv:
        print(doc)
        return
    template = (HERE / "fonts.template.md").read_text()
    DOC.write_text(template.replace("<!-- table: fonts -->", doc)
                   .replace("<!-- characters -->", html.escape(" ".join(f"U+{ord(c):04X}" for c in chars))))
    print("docs/fonts.md")
    page(fonts, chars)
    print("pages/fonts/")
    shots()


if __name__ == "__main__":
    main()
