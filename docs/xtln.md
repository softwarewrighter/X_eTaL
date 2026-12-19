# .xtln: X_eTaL notation for data

`.xtln` is how X_eTaL writes data to a file and reads it back: a
plain-text form of X_eTaL values, with their element types, shapes,
nesting, names and empty kinds. This page is the design. The decisions
are rules XN1 to XN15 in lang-choices (section 9e); the history and
the roadmap are in docs/plan.md, Saga 37.

## In one example

```
## The finder's settings and its idioms.

## The title shown on the page.
title := "Idioms"
version := 3
languages := "APL" "BQN" "J" "X_eTaL"
grid := 2 3 r_eshape 1 2 3 4 5 6
ready := 1 = 1

## The database connection: an object, a tuple of name-value pairs.
db := (("host", "x.local"), ("port", 5432), ("tls", 1 = 0))

## One row per idiom: each field a column of one length.
## table
idiom := (
  ("name", "Sum" "Rev"),
  ("arity", 1 1),
  ("source", "'+ r_/ x" "r_ev x")
)

## Greetings by language code: keys and values.
## dictionary
greeting := (("keys", "en" "fr" "de"), ("values", "Hello" "Bonjour" "Hallo"))

## Lists of different lengths: boxes.
ragged := (e_nclose 1 2 3) c_at (e_nclose 4 5) c_at e_nclose 0 r_eshape 0
```

That file is also an X_eTaL program: `xetal run` evaluates it, and
the values it binds are exactly the values the `.xtln` reader gives.
With one more entry (a Char, `f_irst "X"`) it is
`demos/xtln/cases/settings.xtln`, which the converters read and write
back (docs/xtln-convert.md).

## Principles

1. **A subset of X_eTaL, never a superset (XN1).** Every `.xtln` file
   is a valid `.xtl` file. Data is written in the language's own
   notation, as Lisp's data is its code and Clojure's EDN is Clojure's
   literals: data is code (homoiconic in that direction). Nothing is
   added to the language for it.
2. **No new types (XN2).** Scalars, arrays and tuples, as TU13 says. An
   object, a table and a dictionary are tuples by convention, not new
   kinds of value. A Boolean is X_eTaL's Bool, written `1 = 1` and
   `1 = 0`; 0 and 1 stay Ints.
3. **Values only, by construction (XN3).** The reader is its own small
   parser with no X_eTaL parser or evaluator behind it. It accepts a
   fixed list of value-building forms (below) and nothing else: no
   other names, no functions, lambdas, macros, imports, quads,
   operators or I/O. So a hostile file is as inert as JSON, and
   nothing in it can run (the pickle problem, M4). Fuzz tests check
   the reader.
4. **Doc comments add meaning, never values (XN4).** `##` documents
   the file or the entry below it, as in `.xtl`, and `xetal doc` shows
   a data file's entries. A doc comment never changes a value, so the
   reader and `xetal run` can never disagree. A doc line that is just
   `## table`, `## dictionary` or `## tree`, directly above an entry,
   tells a converter how to read the entry back into JSON, TOML or YAML
   (XN8, XN9, U10); the value is the same either way. A doc line that is just
   `## table`, `## dictionary` or `## tree`, directly above an entry,
   tells a converter how to read the entry back into JSON, TOML or
   YAML (XN8, XN9, U10); the value is the same either way.
5. **Easy to write and read back (XN5).** One canonical writer, so
   `read (write x)` is `x` for every value, and `xetal run (write x)`
   is `x` too.

## The subset (XN6)

An entry is `name := value` at the top level, one per statement (a
newline or `;`). Names follow N1: letters and digits. Comments: `#` to
the end of a line; `##` for documentation.

| Form | Gives | Example |
| ---- | ----- | ------- |
| number literal or strand | Int, Float, or a vector | `42`, `-3`, `2.5`, `1e-9`, `1 2 3` |
| text, or strand of texts | Char vector; Box Char | `"ab"`, `"a" "b"`, `""` |
| `1 = 1`, `1 = 0`, strand `= 1` | Bool; Bool vector | `1 0 1 = 1` |
| `f_irst "c"` | one Char | `f_irst "x"` |
| literal shape `r_eshape` literal items | a one-item vector, or an array of rank 2 | `1 r_eshape 7`, `1 r_eshape e_nclose "a"`, `2 3 r_eshape 1 2 3 4 5 6` |
| `0 r_eshape 0`, `""`, `0 r_eshape e_nclose ""` | an empty array of a kind | |
| `e_nclose` values joined by `c_at` | boxes of arrays | `(e_nclose 1 2) c_at e_nclose 3` |
| `1 r_eshape e_nclose` value | one box | `1 r_eshape e_nclose 1 2 3` |
| `( , )` | a tuple, nested, across lines | `(1, "a", 2.5)` |

The count of `r_eshape`'s items must be the product of its shape: the
reader never cycles items (the writer never needs it). Anything else
is an error that names the form and its line.

## Conventions on tuples (XN7 to XN9)

These are ways of reading a tuple, not types. The value is the same
whether a program uses the convention or not.

- **An object (XN7)** is a tuple of two or more `("name", value)`
  pairs with distinct names: `db := (("host", "x.local"), ("port",
  5432))`. Its type is `((Char, Char), (Char, Int))`, and the names
  travel with the value, as JSON's keys do. A pair whose first part is
  a text is a one-field object (X_eTaL has no one-part tuple). An
  empty object is an absent entry.
- **A table (XN8)** is an object whose values are vectors of one
  length, the columns: `idiom := (("name", "Sum" "Rev"), ("arity", 1 1))`.
  It is struct-of-arrays, as Rosetta's data and the data-structures
  repository's parallel arrays are. A missing cell is its kind's fill,
  with a Bool column `<name>Given` beside it marking which cells were
  present.
- **A dictionary (XN9)** is an object with exactly two fields, `keys`
  and `values`, vectors of one length: keys are data, not a schema
  (see "Dictionaries" below for why).

## Reading and writing from a program (XN10 to XN12)

- **At build time, `d_ata<` (XN10):**
  - `"d:" d_ata< "settings.xtln"` binds each entry under the alias, as
    `u_se<` binds a library's names: `d:title`, `d:db`. The file is
    found beside the program and read when the program is compiled, so
    every type is exact.
  - It is an import: the reader reads the file, and the canonical
    writer writes what it read as a library (`l:db := ...`). The values
    go into the program as values, never as the file's own text, so a
    string in the file cannot inject code, and a file the reader
    refuses is a compile error naming its line. A doc line that would
    run (`## >>`) is not copied.
  - Each field of an object is also an export, a leaf named in camel
    case after its object: `d:dbHost`, `d:dbPoolSize` for a nested
    object, `d:dbMaxWait` for the key `"max-wait"`, and a table's
    columns `d:idiomName`, `d:idiomArity`. A key with no letter or
    digit is named by its place (`d:dbField2`); two exports of one name
    are an error.
  - A `.xtln` file is imported only with `d_ata<`, and `d_ata<` imports
    only a `.xtln` file.
- **A field by name, `f_ield<` (XN11):** `"port" f_ield< "d:db"` finds
  the field while the program is compiled and expands to the export
  that holds it, `d:dbPort`, so its type is exact (5432, an Int). It is
  a macro, not a `[]` built-in, because the result's type depends on
  the name. An unknown name is a compile error listing the fields. It
  works on objects `d_ata<` imported, whose fields the compiler read;
  any other object is taken apart with a tuple pattern
  (`{ ((_, h), (_, p)) -> p }`).
- **At run time, `[]X_GET`, `[]X_PUT` and `[]X_TEXT` (XN12, XN15):**
  - `("app.xtln", "db") []X_GET (("host", ""), ("port", 0))` reads the
    entry `db` of a file the program meets only when it runs. Its type
    is the type of the example on the right, which also names the
    fields expected.
  - That type is fixed where the program is compiled and passed to
    `[]X_GET`, so an empty example (`0 r_eshape 0.0`) still says
    Float. In a function that takes any type there, the type is not
    known, and the use is refused when the program is compiled, never
    guessed when it runs. A condition in the example (`1 = 1`) reads a
    Bool. Run untyped (`xetal run --untyped`), the example's value
    gives the type, and an empty array in it is refused.
  - A missing entry (the error lists the entries), a different type, a
    different shape (a scalar for a vector, another rank), or different
    field names is an error naming the file, the entry and what
    differs. The example's values are never used, only its type, shape
    and names.
  - `"out.xtln" []X_PUT ("db", db)` writes one entry in the canonical
    form: it replaces the entry of that name or comes after the others,
    and the rest of the file is kept, doc lines included. It gives the
    file's length in characters.
  - `[]X_TEXT ("app.xtln", "db")` gives an entry as text, written as
    `.xtln` writes it, whatever its type: for a program that has no
    type to give, which reads the text further itself (`n_umbers`).
  - A relative file is found beside the program, as `[]T_ABLE` finds
    its file (QD9).
- **In memory, `[]X_READ` and `[]X_SHOW` (XN16):**
  - `text []X_READ example` reads a text that holds one value, with no
    entry name, by the rules of `[]X_GET`: `"(\"port\", 5432)" []X_READ
    ("port", 0)` gives `("port", 5432)`. A text holding an entry
    (`db := 5`), two values or none is refused.
  - `[]X_SHOW value` gives the text `[]X_PUT` would write for the
    value, so `([]X_SHOW v) []X_READ v` is `v`.
  - A library that reads another format (JSON, TOML, YAML) into its own
    nodes writes them as `.xtln` text and reads that with an example:
    the type checks are this reader's, made once.
  - `"f.xtln" []L_IST "rows"` and `("f.xtln" "cells") []T_ABLE ("rows"
    "cols")` read a `.xtln` file as they read a TOML one: a list is an
    entry that is a vector of texts, and a table an entry that is an
    object of objects of texts, a missing cell the empty text. Any
    other file is read as TOML.
  - `xetal data --json FILE` gives the file as JSON, for a tool in
    another language: an object becomes a JSON object, a text a
    string, a Char matrix its rows as strings, any other array nested
    arrays, a tuple an array.
  - The canonical writer lays out a tuple on one line when it fits in
    72 columns, and otherwise a part per line, indented two more; a
    pair whose first part is a key keeps the key on the opening line.

## Dictionaries: pairs or two vectors (Q13)

A dictionary's keys are data, not a schema: languages, user ids,
words. There are two ways to write one.

| | Pairs `(("en", "Hello"), ("fr", "Bonjour"))` | Two vectors `(("keys", "en" "fr"), ("values", "Hello" "Bonjour"))` |
| - | - | - |
| Uniform with objects | yes | yes: it is an object with two fields |
| Size | fixed when the program is compiled; one tuple part per key | any; read at run time too |
| Value types | may differ per key | one type for all values |
| Array operations (lookup by `i_ndexOf`, sort, filter, count) | none: a tuple has no array operations | all of them |
| Type | grows with every key, ((Char, Char), (Char, Char), ...) | fixed: (Box Char, Box Char) |
| Lookup | `"fr" f_ield< "d:greeting"`, checked when compiled | `(keys i_ndexOf e_nclose "fr") s_elect values`, checked at run time |
| JSON form | an object | an object (with the converter's `--dict`) |

**Recommendation: two vectors.**

- Use an object (pairs) when the keys are a schema, known when the
  program is written (`host`, `port`).
- Use a dictionary (two vectors) when the keys are data. It scales,
  works at run time, and every array function applies.
- Spelled as an object with `keys` and `values`, it needs no doc
  comment and no new type.
- A converter from JSON cannot tell the two apart (both are JSON
  objects). It writes objects unless told `--dict PATH`, and writes a
  dictionary only when every value has one type.

## Row helpers for tables (Q3)

A table is a tuple of columns. Whole-column work is ordinary array
code (`(d:idiomArity = 1) r_eplicate d:idiomName`). Row-wise work
(take row 7, keep the rows a mask selects, sort the rows by a column)
must touch every column, and "any tuple of equal-length columns" has
no one type a built-in can declare (it would need row polymorphism).
The possibilities:

| Option | Pros | Cons |
| ------ | ---- | ---- |
| (a) `[]` built-ins with special typing (`i []R_OW t`, `m []K_EEP t`, `p []O_RDER t`) | short, generic, any table | a special case in the checker, against rule 6 (built-ins follow the rules of user functions); the most work |
| (b) `d_ata<` writes typed helpers per table (`d:r_owIdiom i`, `d:k_eepIdiom m`) | exact types; no checker change | names multiply; only for data read at build time |
| (c) macros over a written-out tuple: `m k_eepRows< (name, arity)` expands to `(m r_eplicate name, m r_eplicate arity)` | general; no checker change; any table, at run time too | the columns are named at the call |
| (d) column-wise only: no helpers | nothing new; teaches array style | verbose for wide tables |
| (e) a table as one boxed text matrix (as `[]T_ABLE` gives) | rows and columns are matrix operations | the column types are lost; numbers need `n_umbers` |

**Recommendation: (c) now, with (d) as the baseline.**

- Three system macros expand a written-out tuple of columns into
  per-column calls, evaluating their left side once. They give exact
  types with no change to the checker, and work for data read at build
  time or at run time:
  - `c"m" k_eepRows< c"(name, arity)"` is `(m r_eplicate name, m
    r_eplicate arity)`: the rows a mask keeps;
  - `c"g_rade arity" o_rderRows< c"(name, arity)"` selects every
    column by the order;
  - `c"7" r_ow< c"(name, arity)"` is row 7, a tuple of one item from
    each column.
- Revisit (a) when checked `::` signatures (T4) exist, if row-wise
  work turns out common.

## Use cases and their forms

The converters (docs/xtln-convert.md, demos/xtln/) show each case
round-tripping JSON to `.xtln` to JSON, and the same through TOML and
YAML.

| Case | JSON | `.xtln` |
| ---- | ---- | ------- |
| U1 scalars | `{"version": 3}` | `version := 3` |
| U2 a list | `{"tags": ["a", "b"]}` | `tags := "a" "b"` |
| U3 a matrix | `{"grid": [[1,2,3],[4,5,6]]}` | `grid := 2 3 r_eshape 1 2 3 4 5 6` |
| U4 ragged lists | `{"r": [[1,2,3],[4,5],[]]}` | `r := (e_nclose 1 2 3) c_at (e_nclose 4 5) c_at e_nclose 0 r_eshape 0` |
| U5 an object | `{"db": {"host": "x", "port": 5432}}` | `db := (("host", "x"), ("port", 5432))` |
| U6 a mixed list | `{"pair": [1, "ab", 2.5]}` | `pair := (1, "ab", 2.5)` |
| U7 a table | `{"idiom": [{"name": "Sum", "arity": 1}, {"name": "Rev", "arity": 1}]}` | `idiom := (("name", "Sum" "Rev"), ("arity", 1 1))` |
| U8 a missing field | `[{"n": "a", "note": "x"}, {"n": "b"}]` | `(("n", "a" "b"), ("note", "x" ""), ("noteGiven", 1 0 = 1))` |
| U9 a dictionary | `{"greeting": {"en": "Hello"}}` with `--dict greeting` | `greeting := (("keys", ...), ("values", ...))` |
| U10 a tree | any nesting deeper than these | node columns: kind, parent, key, text (a table) |
| U11 a date | TOML `d = 2026-12-03` | `d := "2026-12-03"` |
| U12 null | `{"x": null}` | absent |
| booleans | `true`, `false` | `1 = 1`, `1 = 0` |

What JSON, TOML or YAML can say that `.xtln` keeps only by convention:

- key order (kept);
- a null in a list (refused, with where, unless the converter is told
  to fill it);
- an empty object or an empty list with no element type (written as
  absent, or `0 r_eshape 0`);
- a list mixing kinds, Ints with Floats included (a tuple, U6, so each
  item keeps its kind);
- a list of one item that is not a scalar, and a two-item list whose
  first item is a text (it reads back as a one-field object, XN7);
- a list of objects that is not a table, each with one field (it reads
  back as one object).

What `.xtln` keeps that they lose:

- the element type;
- rank and shape;
- the kind of an empty array;
- tuples;
- Int against Float (`3` against `3.0`).

## Security (XN13, XN14)

A data file may come from anyone, so reading one must never run
anything, as unpickling a Python pickle or loading some YAML can.
`.xtln` is safe by construction rather than by a mode to switch on:

- **The reader runs nothing (XN3).** It is its own parser of the
  value forms of XN6, over X_eTaL's own lexer, so numbers and strings
  read exactly as in a program (the Rust crate `xetal-xtln`, which
  depends on no evaluator and builds for the browser too). A
  function, a lambda, a quad (`[]N_PUT`), a macro, `u_se<` or any
  name it does not know is an error naming the line; there is no
  include, so a file cannot make the reader open another. `d_ata<`
  puts values into a program as values, never as source text parsed
  again (XN10). `demos/xtln/cases/hostile.xtln` shows a quad refused.
- **A data file is not a program (XN13).** Every `.xtln` is valid
  X_eTaL (XN1), so running one would evaluate whatever a hostile file
  holds. `xetal data FILE` shows a data file's values through the
  reader (`--types`, each entry's type) and runs nothing. `xetal run`
  (and `xetal FILE`, for a `#!` script) runs a `.xtl` file; any other
  file only when it is marked executable (`chmod +x`), as a script
  is, and an executable `.xtln` or `.xtlm` with a warning, since
  neither is meant to be run. A host with no executable mark (Windows,
  the browser) runs only `.xtl`. The extension is a convention, not
  the boundary: a hostile `.xtln` renamed `.xtl` and run is a program
  someone chose to run. The boundary is the loading API: the reader,
  `d_ata<` and `[]X_GET` take values, never code.
- **Limits (XN14).** `r_eshape` must be given every item its shape
  holds and never repeats items (XN6), so a small file cannot declare a
  huge array. The reader also refuses, naming the line, a file past a
  size, nesting past a depth, more items than a count, and a string
  past a length; the limits are generous by default, and a caller may
  set them. Stack overflow and memory exhaustion become ordinary
  errors.
- **Types are checked at run time (XN12).** `[]X_GET` compares the
  file with the example's type and field names, so a file cannot hand
  a program a shape it did not expect.
- **What a file shows is what it holds.** The reader refuses control
  characters (other than tab and line ends) and the characters that
  change the direction text is shown in (bidirectional overrides,
  isolates and marks), anywhere in the file, so text cannot display
  other than it is. The canonical writer writes every other
  character as itself (a glyph such as APL's iota stays readable),
  with escapes for a quote, a backslash, a newline and a tab, and
  refuses the characters the reader refuses, and a carriage return.
- **Tested against hostile input.** Property tests give the reader
  arbitrary text and good files with bytes changed: it never panics,
  and the limits hold; `read (write x)` is `x` for generated values of
  every kind (XN5). `just check-xtln` checks that the reader and
  `xetal run` agree, values and types, on every case and on every form
  the converters write (XN1).

## Comparison and interoperation

Close relatives, to compare with:

- **Lisp S-expressions and Clojure's EDN:** data written as the
  language's own literals, which is the homoiconic model `.xtln`
  follows. EDN's maps, sets and tagged literals are the parts `.xtln`
  answers with conventions, not types.
- **Dyalog APL's Array Notation (APLAN):** APL's literals extended so
  that arrays, namespaces and nested data are written as APL; the
  nearest array-language precedent. It adds syntax to the language,
  where `.xtln` stays a subset.
- **Rebol and Red:** code and data share one notation.
- **NumPy's `.npy`:** a dtype and a shape in a header, then the items;
  the shaped-array half of `.xtln`, in binary.

Formats to interoperate with, beyond JSON, TOML and YAML (in order of
value):

1. **CSV and TSV:** a table (XN8) to and from a header row and columns.
   Simple, and asked for wherever data comes from spreadsheets.
2. **`.npy`:** shaped numeric arrays to and from NumPy, for the ML
   repositories.
3. **Apache Arrow and Parquet:** columnar tables, the same
   struct-of-arrays model as XN8, at scale. Through a native extension
   (X_eTaL-extensions), not the reader.
4. **EDN:** a converter shows how close `.xtln` is to Lisp-style data.
5. **MessagePack and CBOR:** binary JSON, for compact exchange, if a
   sibling needs it.
6. **NetCDF, HDF5 and Zarr:** labeled, shaped scientific arrays, after
   Saga 36 decides on labeled axes.

## Homoiconicity

- **Data is code:** a `.xtln` file is X_eTaL that evaluates to its
  values (XN1). This is the Lisp direction, and it holds exactly.
- **Code is data, nearly:**
  - X_eTaL code can be kept in data as `c"..."` strings (ST5), which
    the tools lex, draw and check.
  - A program's structure can be written as a tree in node columns
    (U10), as Core is printed by `xetal core`.
  - Lisp goes further, with code as lists a program builds and
    evaluates. X_eTaL has no `eval` and no quoted code values, and
    adding them would be a new type and an executable notation, which
    XN2 and XN3 rule out.
  - So `.xtln` is homoiconic one way, and close to it the other way
    through texts and node tables.
