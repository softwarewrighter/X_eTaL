# Text in X_eTaL: what a character is

This page explains what X_eTaL means by a string and a character, what
that guarantees, where it differs from what a reader sees on screen,
and how it compares with other languages. The decisions behind it are
I1, ST2, ST3, ST4, ST5 and QD7 in `docs/lang-choices.md`; the behavior
is pinned by the spec cases `eval/text-code-points`,
`eval/text-split-glyphs` and `eval/reject-uchar-beyond-ascii`.

Code points are written `U+00E9` here because this page is ASCII-only;
the spec cases hold the real characters.

## The model in one sentence

A string is a one-dimensional array whose items are characters, and a
character is one Unicode scalar value (a code point, excluding the
surrogates), never a byte and not necessarily a glyph.

## Three words that are easy to confuse

- A **byte** is 8 bits of an encoding. UTF-8 spends one to four bytes
  on a code point. X_eTaL has no byte type and no byte strings.
- A **code point** (Unicode scalar value) is one number of the Unicode
  table, `U+0000` to `U+10FFFF`. This is X_eTaL's character.
- A **glyph**, or in Unicode's terms an extended grapheme cluster, is
  what a reader sees as one letter or symbol. It is often one code
  point, but it can be several: `e` followed by a combining acute
  (`U+0065 U+0301`) is one glyph, a flag is two regional indicators,
  and a family emoji is three people joined by two zero-width joiners
  (`U+200D`), five code points.

So X_eTaL's "character" means code point. It is not a byte, and for
most text it is also a glyph, but not for all text.

## What follows from the model

| Question | Answer | Why |
| -------- | ------ | --- |
| Is `"a"` a scalar? | No: a 1-element vector (ST3) | there is no character literal |
| Are there scalar characters? | Yes, as values: `f_irst "abc"` has shape empty | an item of a Char vector is a scalar Char |
| What does `t_ally` count? | code points (ST2) | one item per code point |
| Is `t_ally` cheap? | yes, constant time | the length is stored |
| Is indexing cheap? | yes, `3 s_elect t` is constant time | items are whole code points, not bytes |
| Can an operation produce invalid text? | no | every item is a whole code point; no array function can cut an encoding |
| Can an operation split a glyph? | yes | `t_ake`, `d_rop`, `r_ev`, `s_elect` work per code point |
| Are two spellings of the same glyph equal? | no | no normalization: precomposed `U+00E9` and `e U+0301` differ (`m_atch` gives 0) |
| How are characters ordered? | by code point | `s_ort` and `<` compare numbers, not a locale's collation |
| What does `[]U_CS` give? | the code point of each character, any value | `[]U_CS` of a grinning face is 128512 |
| What does `[]U_CHAR` take? | codes 0 to 127 only (QD7) | larger codes are `error[domain]` (ask X16) |
| How is a file read? | `[]N_GET` decodes UTF-8 into code points | a file that is not UTF-8 is `error[io]`; there is no byte reading |
| How is it written? | `[]N_PUT` encodes code points as UTF-8 | |
| Upper and lower case? | X_eTaL-libraries' Strings, ASCII letters only | built on `[]U_CHAR` (X16) |
| How wide is a character on screen? | always one column to `d_isplay` | no width table: wide (CJK, emoji) and zero-width (combining marks, joiners) characters misalign a character matrix |

## Does taking five characters always work?

It always gives five whole code points, so it never breaks the text's
encoding, and the result is valid wherever text is accepted. Whether
it gives five glyphs depends on the text:

- **One code point per glyph, so take, drop, reverse and select act on
  glyphs**: ASCII; Latin-1 and most European letters when they are
  precomposed (the form keyboards and most files produce, NFC); Greek;
  Cyrillic; most CJK ideographs; Hangul syllables when precomposed;
  most single emoji.
- **Several code points per glyph, so an operation can split one**:
  letters followed by combining marks (decomposed text, NFD, and many
  scripts such as Devanagari or Thai, where vowel signs combine); emoji
  with skin-tone modifiers or variation selectors; zero-width-joiner
  sequences (families, professions); flags; Hangul written as separate
  jamo.

Examples, from `eval/text-split-glyphs`:

- `r_ev` of `h e U+0301 l l o` moves the accent onto the `l`: each
  code point is reversed, and the combining mark now follows a
  different letter.
- `2 t_ake` of the same text keeps `h e` and drops the accent.
- `2 t_ake` of two flags gives the first flag (two code points).

## How other languages count

| Language | A string is | Its length counts | Index by position |
| -------- | ----------- | ----------------- | ----------------- |
| X_eTaL | an array of code points | code points | constant time |
| APL (Dyalog Unicode), BQN | an array of code points | code points | constant time |
| Python 3 | a sequence of code points | code points | constant time |
| Rust | UTF-8 bytes | bytes (`len`); code points by scanning (`chars().count()`) | by byte, only at a code point boundary; glyphs need a crate |
| Go | UTF-8 bytes; a rune is a code point | bytes | by byte |
| Julia | UTF-8 bytes | code points, by scanning (`length`) | by byte index |
| Java, JavaScript, C# | UTF-16 code units | code units: an emoji counts 2 | by code unit; can split a surrogate pair |
| Swift | a collection of grapheme clusters (`Character`) | glyphs, by scanning | not by integer |
| C | bytes | bytes | by byte; nothing checks encoding |

X_eTaL takes the APL, BQN and Python model: fixed-size items make
counting and indexing constant time and make broken encodings
impossible, at the cost of memory (each character is a whole
evaluator value, several times the 4 bytes of the code point) and of
glyph awareness. Rust's model saves memory and keeps the bytes, but
cannot index by character; Swift's counts glyphs, at the cost of
scanning and of Unicode tables in the language.

## So, is "a list of characters" accurate?

Yes, with "character" meaning code point. A video, blog post or page
may say "a string is a list of characters, so `t_ally` counts them",
as long as nothing implies that a character is a byte or always one
glyph. Where it matters, say "code points" or add: "for ASCII and
most written languages each character is one letter on screen;
accents written separately, joined emoji and flags take several".

Plain, raw and code strings (`"..."`, `r"..."`, `c"..."`) all give the
same Char vector (ST4, ST5): `t_ally "a\\b"` and `t_ally r"a\b"` are
both 3, and `c"1 + 2" m_atch "1 + 2"` is 1.

## Known limits and open questions

None of these is decided; each is in `docs/lang-choices.md` section
15 for a decision with the user.

1. Glyph-aware operations (split into grapheme clusters, count, take
   and drop by glyph) need Unicode segmentation tables. Candidates: a
   library over a native extension, or the "Unicode text as a library
   type" item already deferred in section 13.
2. Normalization (NFC/NFD) to compare or search text written two ways.
3. `[]U_CHAR` beyond 127 (ask X16). QD7 limits it "since source is
   ASCII", but I1 has since let strings hold any Unicode, so the
   reason no longer applies, and `[]U_CS` already returns any code
   point.
4. Display width in `d_isplay` and character matrices: wide and
   zero-width characters misalign columns.
5. Bytes: reading or writing a file that is not UTF-8 is not possible.
