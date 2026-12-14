# Fonts for X_eTaL

X_eTaL source is plain ASCII, so any monospace font can show it as
typed. The decorated form, the one `xetal render`, the REPL, the
editor and the pages draw, uses characters most programming fonts
lack: the combining underline that marks a function, small raised
letters for namespaces, raised and lowered digits for powers and axes,
APL's alpha, omega, lamp and quad, arrows, the diamond and the math
signs. A font that lacks one leaves the terminal or editor to borrow
it from another font (at another size, weight or height) or to show
an empty box.

This page measures each candidate font from its file and shows them
side by side:

- [The comparison page](https://softwarewrighter.github.io/X_eTaL/fonts/):
  pick up to four fonts, in your order, at any size; the same program
  drawn and typed, the look-alike characters, and every character the
  drawn form uses, with what a font lacks outlined in red. "Fill the
  gaps from JuliaMono" shows a font with JuliaMono as its fallback.
- `scripts/fonts.py` (`just fonts`) fetches the fonts (each pinned by
  SHA-256 in `scripts/fonts/fonts.toml`), measures them, and writes
  this page, the comparison page and the pictures.

## Recommendation

Use **JuliaMono**. It has every character, its combining underline
sits under its letter, its raised digits share one height, and its 0,
O, 1, l and I are all distinct. **Noto Sans Mono** is also complete;
its arrows are drawn small. To keep a font you like (Fira Code,
JetBrains Mono, Hack, Source Code Pro), set JuliaMono as its fallback,
so the characters it lacks come from JuliaMono:

- VS Code: `"editor.fontFamily": "'Fira Code', JuliaMono, monospace"`
- iTerm: Settings, Profiles, Text, "Use a different font for non-ASCII
  text", and choose JuliaMono there.

![JuliaMono, Noto Sans Mono, DejaVu Sans Mono and Source Code Pro side by side](../images/fonts-complete.png)

![Fira Code, JetBrains Mono, Hasklig and Hack side by side](../images/fonts-popular.png)

## Tiers

- **Tier 1** draws every character, with the underline under its
  letter.
- **Tier 2** borrows a few characters (at most ten), or has them all
  but draws the underline beside its letter.
- **Tier 3** borrows many.

The underline is the combining low line, U+0332. A font that defines
it as a mark puts it under the letter before it. DejaVu Sans Mono
defines it as an ordinary character with a width of its own, so a
browser, or an editor built on one (VS Code), draws it after the
letter: `c_at` where `c` should be underlined. Where X_eTaL draws in
color (`--color`, the REPL, the editor) the underline is the
terminal's own underline attribute, which needs no glyph.

Code ligatures do not count toward a tier. X_eTaL's drawn form already
shows `:=`, `->`, `!=`, `<=`, `>=` and `|>` as single glyphs of its
own, so a font's ligatures only change typed ASCII. In the fonts here
they turn the same pairs into arrows and math signs and leave every
X_eTaL token (`r_/_12`, `o_-_12`, `'{ _l * _r }`) as it is.

## Measured

<!-- table: fonts -->

"Raised digits" is how far apart the tops of the raised 0 to 9 are,
as a share of the font's size: 1% or more is visible beside a raised
1, 2 or 3, which come from an older Unicode block and are often drawn
apart from the rest. "Code ligatures" is whether the font has
contextual alternates (`calt`), which is how programming ligatures are
made. A Nerd Fonts build is the maker's font with icons added (renamed
where its license reserves the name), used where the maker publishes
no archive of the regular face; the icons are private-use characters,
none of them among those measured. Nerd Fonts renames a font whose license
reserves its name: **SauceCodePro** is Source Code Pro with the icons
added (it measures the same, and both are free), Terminess is
Terminus.

Look-alikes: in every font here 0 has a dot or a slash, so it differs
from O, and 1, l, I and | are distinct; the comparison page shows them
large, with rn and m, 5 and S, 2 and Z, 8 and B, and the punctuation.

The characters measured, read from the renderer's glyph tables:
<!-- characters -->

## Fonts left out

Every font on the comparison page is free and may be redistributed;
each is served from this site beside its license. Left out:

- **Menlo** (macOS) and **Consolas** (Windows), VS Code's default
  fonts there, and **Monaco** and **SF Mono**: they come with the
  operating system and may not be redistributed. Measured earlier
  against the font files: Menlo has every character but the lamp;
  Monaco lacks six and draws its arrow, alpha, omega, lamp, raised c
  and quad badly.
- **Droid Sans Mono**, VS Code's default on Linux (most Linux systems
  substitute DejaVu Sans Mono for it): free (Apache 2.0), but not yet
  measured.
- **Code New Roman**: its license is "All Rights Reserved" with
  freeware terms that do not clearly allow redistribution.
- **monofur**: freeware that may be passed on only with its text file,
  with no permission to change it; its author asks to be told before
  it goes on a server.

## Installing JuliaMono

On macOS, with [Homebrew](https://brew.sh):

```bash
brew install --cask font-juliamono
```

or download `JuliaMono-ttf.zip` from the
[JuliaMono releases](https://github.com/cormullion/juliamono/releases),
unzip it, double-click `JuliaMono-Regular.ttf` and click Install in
Font Book; then quit and restart the terminal (iTerm reads its font
list at launch) and choose JuliaMono (iTerm: Settings, Profiles,
Text, Font). On Linux, copy the `.ttf` files to `~/.local/share/fonts`
and run `fc-cache -f`; on Windows, right-click a `.ttf` and choose
Install.
