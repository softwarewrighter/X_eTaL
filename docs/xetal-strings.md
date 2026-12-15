# Strings in X_eTaL: bytes, code points, characters and glyphs

This page defines what X_eTaL means by a string and a character, how a
string is stored, what that guarantees, where it differs from what a
reader sees on screen, and how it avoids the problems Rust has with
indexing into a `String`. The decisions behind it are I1, ST2, ST3,
ST4, ST5 and QD7 in `docs/lang-choices.md`; the behavior is pinned by
the spec cases `eval/text-code-points`, `eval/text-split-glyphs` and
`eval/reject-uchar-beyond-ascii`.

Code points are written `U+00E9` here because this page is ASCII-only;
the spec cases hold the real characters.

## Definitions

- **Byte**: 8 bits. Text is stored in a file, sent over a network or
  held in memory as bytes, in some encoding. X_eTaL's `Byte` type
  holds one, 0 to 255, as data (T12); no X_eTaL value is "a byte of
  text", and no built-in turns a Byte into a Char or a Char into a
  Byte (see "Bytes are data, never text" below).
- **Encoding**: the rule that turns code points into bytes. UTF-8,
  the encoding of X_eTaL's files, spends 1 byte on an ASCII code
  point, 2 on most other Latin, Greek and Cyrillic letters, 3 on most
  CJK and 4 on emoji. UTF-16 spends 2 or 4; UTF-32 always 4.
- **Code point** (Unicode scalar value): one number of the Unicode
  table, `U+0000` to `U+10FFFF`, excluding the surrogates
  `U+D800`-`U+DFFF`. `U+0041` is `A`, `U+00E9` is precomposed
  e-acute, `U+0301` is a combining acute accent, `U+1F600` is a
  grinning face.
- **Character** (X_eTaL's term, the type `Char`): exactly one code
  point. This is a definition, not an approximation: whenever X_eTaL
  says character, it means code point.
- **Glyph** (Unicode's extended grapheme cluster): what a reader sees
  as one letter or symbol. Usually one code point; sometimes several:
  `e U+0301` is one glyph made of two code points, a flag is two
  regional indicators, and a family emoji is three people joined by
  two zero-width joiners (`U+200D`), five code points.
- **String**: a one-dimensional array of characters (ST3), so a
  string is a sequence of code points. `"abc"` has three items;
  `"a"` is a one-item vector (there is no character literal), and an
  empty string `""` has none. An item taken out of a string is a
  scalar `Char` (`f_irst "abc"` has an empty shape).

In short: a byte is storage, a code point is a number, a character is
X_eTaL's name for one code point, and a glyph is what the eye sees.

## How a string is stored

A string never shows its bytes. No built-in tells how many bytes a
string takes or gives the bytes of its encoding; `t_ally` counts
characters, `[]U_CS` gives code points, and files are read and written
whole, as text.

Inside the evaluator (this describes the implementation at bcdd3530,
measured on a 64-bit build; it is not part of the language, and may
change without changing any program's result):

- A string is an `Array` of `Value`s: a shape (one length), the items
  in a vector, and the kind of its items (characters, so that an empty
  string is still a string, T9). The array header is 56 bytes, behind
  a reference-counted pointer.
- Each character is a `Value::Char`, a Rust `char` (4 bytes, a code
  point) inside the evaluator's value enum, which is 32 bytes. Every
  character costs the same 32 bytes, ASCII or not; there is no compact
  form for ASCII or Latin-1 text.
- So `"hello"` holds 5 items of 32 bytes (160 bytes) plus the header,
  where its UTF-8 file form is 5 bytes. Text is several times larger
  in memory than on disk, the price of fixed-size items.

At the edges, text is UTF-8:

- `[]N_GET` reads a file's bytes, decodes UTF-8 and gives a Char
  vector of its code points. A file that is not valid UTF-8 is
  `error[bad-text]`, naming the byte (nothing is guessed or
  replaced).
- `[]N_PUT` encodes the characters as UTF-8 and writes them; it
  returns how many characters it wrote, not bytes.
- Source files are UTF-8 too; outside string literals and comments
  they are ASCII (I1).

Another encoding is named with the tuple twins, `[]N_GETE (file,
enc)` and `t []N_PUTE (file, enc)`, where `enc` is `"utf-8"` or
`"latin-1"` (ST7): a file in Latin-1 (`caf` then the byte 0xE9) reads
as `cafe` with its accent, and writing a character Latin-1 cannot hold
(the euro sign) is `error[unencodable]` and writes nothing. A UTF-8
byte-order mark at the start of a file is dropped; Windows line
endings are kept, `\r\n` as two characters. `[]N_PUT` writes UTF-8
with no mark and the newlines it is given. UTF-16 is not offered yet.

## Bytes are data, never text

A `Byte` holds 0 to 255 (T12): its own kind of item beside the numbers
and the characters, so a Byte vector or matrix is an ordinary array,
printed as `0x` and two hex digits (`0x48 0x69 0xff`) so it never reads
as an Int or as text. Bytes are what a binary file, a checksum or a hash is made
of; they are not text, and the language keeps the two apart:

- No built-in converts a Char to a Byte or a Byte to a Char, and an
  array never holds both. `[]U_CHAR b_yte 65` is a type error, not
  `A`: which character a byte stands for depends on an encoding, and
  in UTF-8 a byte above 127 is only part of a character.
- Text and bytes meet only through an encoding, written in a library
  over Bytes and Ints (UTF-8, UTF-16, Latin-1): code points from
  `[]U_CS`, bytes from `b_yte`, and the arithmetic between them done
  in Int, since a Byte is not a number.
- The conversions are checked, never casts: `b_yte n` is an error
  outside 0 to 255 rather than keeping the low 8 bits, and
  `b_yteWrap n` (n m_od 256) is the name for wrapping on purpose.

## Why X_eTaL has no indexing problem

Rust stores a `String` as its UTF-8 bytes. That is compact and keeps
the text as it arrived, but a code point takes 1 to 4 bytes, so:

- `s.len()` is the number of bytes, not of characters;
- the n-th character cannot be found without scanning from the start
  (`s.chars().nth(n)` is linear), so Rust does not offer `s[n]`;
- slicing is by byte offset, `&s[0..k]`, and panics if `k` falls in
  the middle of a code point, because the result would not be valid
  UTF-8;
- counting characters is a scan (`s.chars().count()`), and glyphs need
  a separate crate (`unicode-segmentation`).

X_eTaL decodes once, at the edge, into fixed-size items, so:

- `t_ally` is the number of characters, read from the stored shape in
  constant time;
- the n-th character is `n s_elect t`, in constant time, as for any
  array;
- every array function (`t_ake`, `d_rop`, `r_ev`, `s_elect`, `c_at`,
  `r_eshape`, rotate, reduce) moves whole items, so no result can hold
  part of a code point, and nothing can produce invalid text: there is
  no byte offset to get wrong, and nothing to panic about;
- text is just an array: rank, shape, axes and every array idiom work
  on it with no string-specific API.

The trade: memory (32 bytes per character, against 1 to 4 in UTF-8),
a decoding pass at each file read and write, and no access to the
original bytes. This is also the model of APL, BQN and Python 3.

## What the model does not do: glyphs

Because a character is a code point, an array function works per code
point, and a glyph made of several code points can be split. It never
breaks the encoding; it can break what the reader sees. From
`eval/text-split-glyphs`:

- `r_ev` of `h e U+0301 l l o` moves the accent onto the `l`.
- `2 t_ake` of the same text keeps `h e` and drops the accent.
- `2 t_ake` of two flags gives the first flag (two code points).

So does taking five characters always work? It always gives five
whole code points, valid text anywhere. It gives five glyphs exactly
when each glyph is one code point:

- **One code point per glyph** (take, drop, reverse and select act on
  glyphs): ASCII; Latin-1 and most European letters when precomposed
  (NFC, what keyboards and most files produce); Greek; Cyrillic; most
  CJK ideographs; precomposed Hangul syllables; most single emoji.
- **Several code points per glyph** (an operation can split one):
  letters with separate combining marks (NFD text, and scripts such as
  Devanagari or Thai, whose vowel signs combine); emoji with skin-tone
  modifiers or variation selectors; zero-width-joiner sequences;
  flags; Hangul written as separate jamo.

## Counting what a person sees: `g_lyphs` (ST8)

`g_lyphs t` splits a text into its glyphs, Unicode's extended grapheme
clusters (UAX 29), one box per glyph. Characters stay code points; a
glyph array is an ordinary nested array, so every array function works
by glyph and `e_nlist` joins the glyphs back (`e_nlist g_lyphs t` is
`t`). From `eval/glyphs`:

| Text | Code points (`t_ally t`) | Glyphs (`t_ally g_lyphs t`) |
| ---- | ------------------------ | --------------------------- |
| hello | 5 | 5 |
| cafe with precomposed `U+00E9` | 4 | 4 |
| cafe with `e U+0301` | 5 | 4 |
| three ideographs | 3 | 3 |
| thumbs up with a skin tone | 2 | 1 |
| family (two zero-width joiners) | 5 | 1 |
| flag | 2 | 1 |
| Hindi namaste | 6 | 3 |
| Korean han as three jamo | 3 | 1 |

`e_nlist r_ev g_lyphs t` reverses by glyph, keeping each accent on its
letter; `e_nlist 4 t_ake g_lyphs t` takes four glyphs. Segmentation
follows the Unicode version of the pinned `unicode-segmentation` crate,
so glyph counts can change when it is upgraded; code point counts
never do. Unicode's rules approximate perception: a font without a
joined emoji shows several pictures where the rules count one, and a
ligature such as fi is two glyphs.

## Everything in one table

| Question | Answer |
| -------- | ------ |
| What is a character? | one code point (ST2) |
| Is `"a"` a scalar? | no: a 1-element vector (ST3); there is no character literal |
| Are there scalar characters? | yes, as values: `f_irst "abc"` has an empty shape |
| What does `t_ally` count? | characters (code points), in constant time |
| Can a program see a string's bytes or byte length? | no |
| How much memory per character? | 32 bytes in the evaluator today, for every character |
| Is indexing by position cheap? | yes, constant time |
| Can an operation produce invalid text? | no: items are whole code points |
| Can an operation split a glyph? | yes, as above |
| Are two spellings of the same glyph equal? | no: no normalization, so precomposed `U+00E9` and `e U+0301` differ (`m_atch` gives 0) |
| How are characters ordered? | by code point (`s_ort`, `<`), not by a locale's collation |
| `[]U_CS` | the code point of each character, any value (a grinning face is 128512) |
| `[]U_CHAR` | any Unicode scalar value (QD7 amended, ask X16); a surrogate or a code past 1114111 is `error[domain]` |
| Files | UTF-8 by default (`[]N_GET` refuses invalid UTF-8 with `error[bad-text]`, drops a byte-order mark, keeps `\r\n`); `[]N_GETE`/`[]N_PUTE` name `utf-8` or `latin-1` (ST7) |
| Upper and lower case | X_eTaL-libraries' Strings, ASCII letters only (built on `[]U_CHAR`) |
| Width on screen | `d_isplay` measures text by its terminal width, so frames line up around ideographs, emoji and combining accents (spec `display-width`); inside a character matrix the columns are not realigned, since a character matrix is also lines of text already laid out (`d_isplay`'s own result is one) |

## How other languages compare

| Language | A string is | Its length counts | Index by position |
| -------- | ----------- | ----------------- | ----------------- |
| X_eTaL | an array of code points | code points | constant time |
| APL (Dyalog Unicode), BQN | an array of code points | code points | constant time |
| Python 3 | a sequence of code points (stored at 1, 2 or 4 bytes each, by the widest) | code points | constant time |
| Rust | UTF-8 bytes | bytes (`len`); code points by scanning | by byte offset, only at a code point boundary |
| Go | UTF-8 bytes; a rune is a code point | bytes | by byte |
| Julia | UTF-8 bytes | code points, by scanning (`length`) | by byte index |
| Java, JavaScript, C# | UTF-16 code units | code units: an emoji counts 2 | by code unit; can split a surrogate pair |
| Swift | a collection of grapheme clusters (`Character`) | glyphs, by scanning | not by integer |
| C | bytes | bytes | by byte; nothing checks encoding |

Python's per-string choice of 1, 2 or 4 bytes is one way X_eTaL could
store ASCII text more compactly without changing the language (see
below).

## Is "a list of characters" accurate?

Yes. A video, post or page may say "a string is a list of characters,
so `t_ally` counts them", because character means code point. It
should not imply that a character is a byte, or that it is always one
glyph. Where glyphs matter, add: "for ASCII and most written languages
each character is one letter on screen; accents written separately,
joined emoji and flags take several".

Plain, raw and code strings (`"..."`, `r"..."`, `c"..."`) give the
same Char vector (ST4, ST5): `t_ally "a\\b"` and `t_ally r"a\b"` are
both 3, and `c"1 + 2" m_atch "1 + 2"` is 1.

## Decided: one text model, encodings at the edges (D221)

Decided with the user on 2026-11-29 (`docs/lang-choices.md` ST6, ST7,
and QD7 as amended). `[]U_CHAR` for any code point has landed (step 239); file encodings
(step 240) has not, and until it does the Files row marked "today"
describes the behavior.

- **One model, no bytes** (ST6). Text in the language is only ever an
  array of characters. There is no byte type and no encoded string
  type, so no X_eTaL value is a byte offset into encoded text, and
  Rust's indexing problems cannot arise. Encodings exist only where
  text enters or leaves a program.
- **Binary files are decoded at the edge**, as X_eTaL-extensions
  already does: its audio extension decodes Ogg Vorbis, MP3 and WAV in
  Rust and hands X_eTaL samples as Floats, its image extension hands
  pixels as Floats, its digest extension hands a hash. None hands
  X_eTaL bytes. A text decoder is the same: bytes in Rust, characters
  in X_eTaL.
- **Text files** (ST7): UTF-8 by default for reading and writing.
  Reading and writing may name an encoding: UTF-8 and Latin-1 first
  (Latin-1 is each byte as the code point of the same number), UTF-16
  when needed. Writing a character the encoding cannot hold is an
  error, never a substitution. Reading strips a UTF-8 byte-order mark.
  Line endings are kept (`\r\n` stays two characters); a newline option
  is added only if a need appears. The spelling of the encoding
  argument is decided when it is implemented (a quad name has one
  static type, QD7).
- **Other encodings** (Windows-1252, Shift JIS, legacy code pages)
  and heavy ones belong to a text extension, as audio and image formats
  do.
- **`[]U_CHAR`** takes any Unicode scalar value (QD7 amended, ask
  X16). Its 0 to 127 limit rested on "source is ASCII", which I1 lifted
  for strings; it also blocked a Latin-1 decoder written in X_eTaL
  (`[]U_CHAR` of the byte values).
- **Faster text** for an application that only needs ASCII or Latin-1
  is better served by a compact in-memory form (below) than by a new
  type or an 8-bit string library: a library or extension can keep
  bytes internally, but whatever it returns to X_eTaL is a character
  array again.

## Still open

`docs/lang-choices.md` section 15 queues these for a decision with the
user.

1. Normalization (NFC/NFD), to compare or search text written two
   ways; planned first for string literals.
2. Reading a file's bytes as an Int vector of 0 to 255 (numbers, not a
   byte type), so decoders could also be written in X_eTaL.
3. A compact representation for character arrays (one, two or four
   bytes per item, chosen by the widest code point, as Python does): an
   implementation change only, invisible to programs, that would cut
   the memory of ASCII text by up to 32 times.
