# Converting JSON, TOML and YAML to and from .xtln

`demos/xtln/` holds converters written in X_eTaL with built-ins only.
They read JSON, TOML, YAML and `.xtln` (docs/xtln.md) into one node
table, write the table in all four formats, and read each written form
back:

```
xetal run demos/xtln/roundtrip.xtl FILE [--dict NAME]... [--tree NAME]...
```

The format is the file's extension (`.json`, `.toml`, `.yaml`,
`.xtln`). The program prints the file, its node table, the four
written forms, and, for each format, `same` when the form read back
equals the table read from FILE (compared as JSON). `--dict NAME`
writes the entry NAME in `.xtln` as a dictionary (XN9), `--tree NAME`
as its node columns (U10).

## The libraries

| Library | Alias | What |
| ------- | ----- | ---- |
| `Tree.xtl` | `tr:` | the node table: adding nodes, children, a subtree, nulls dropped, rows printed |
| `Json.xtl` | `js:` | JSON read and written; the flow-value parser TOML and YAML share |
| `Toml.xtl` | `tm:` | a subset of TOML read and written |
| `Yaml.xtl` | `ym:` | a subset of YAML read and written |
| `Xtln.xtl` | `xn:` | `.xtln` written and read: a tokenizer and a parser of XN6's forms |
| `roundtrip.xtl` | | the program above |

## The node table

A document is a table with a row for each node, in four columns:

| Column | What |
| ------ | ---- |
| kind | 1 object, 2 list, 3 string, 4 Int, 5 Float, 6 Bool, 7 null |
| parent | the row of the node holding it, 0 for the top; rows count from 1 |
| key | its name in an object, `""` in a list |
| text | a scalar as written: a string's characters, `"true"`, `"2.5"` |

A node's children are the rows whose parent it is, in row order. The
table is struct-of-arrays, as a `.xtln` table is (XN8), and it is the
form U10 writes for a tree.

## What each format reads and writes

**JSON.** Every JSON value. The escapes `\"`, `\\`, `\/`, `\n` and
`\t`; not `\u`. Written with two blanks a level; a list of scalars on
one line.

**TOML.**

- Read: `key = value` lines; `[a.b]` table headers; `[[a.b]]` array of
  tables headers; `#` comments on their own lines or after a value;
  strings in either quote, numbers, `true`, `false`, arrays (across
  lines too) and inline tables.
- A date or time is kept as its text, a string (U11).
- Not read: dotted keys, multi-line strings, comments inside an array.
- Written: one `key = value` line for each field of the top object, in
  order, every nested value inline (`db = { host = "x", port = 5432 }`),
  so the keys keep their order. TOML has no null: a null field is not
  written.

**YAML.**

- Read: block mappings (`key: value`, or the value as an indented
  block below); block sequences (`- item`, `- key: value` starting a
  mapping, `- - item`); flow values (`[1, 2]`, `{"a": 1}`); quoted
  strings; plain scalars (a number, `true`, `false`, `null`, `~`, or
  else a string: the rest of the line); comments on their own lines.
- Not read: anchors, tags, multi-line strings, several documents
  (`---`), comments after a value.
- Written: block style, two blanks a level; a list of scalars, an empty
  list and an empty object in flow style on one line; every string
  double-quoted.

**.xtln.**

- Read: the forms of XN6 alone. A name the reader does not know, a
  function, a quad or an operator is an error naming the line, and
  nothing in the file is run (XN3). `cases/hostile.xtln` shows a quad
  refused.
- A doc line that is just `## table`, `## dictionary` or `## tree`,
  directly above an entry, says how the entry reads back (XN4).
- Written: one entry for each field of the top object that is neither
  null nor an empty object. Every written file is valid X_eTaL:
  `xetal type` gives the types in the table below.

## The use cases

Each case is a fixture in `demos/xtln/cases/` and a golden in `reg/`
(`xtln-u01-scalars` to `xtln-u12-null`); all four formats read back
the same in every one.

| Case | Fixture | Written as `.xtln` | `xetal type` |
| ---- | ------- | ------------------ | ------------ |
| U1 scalars | `u01-scalars.json` | `version := 3`, `ratio := 0.75`, `debug := 1 = 0` | Int, Float, Bool |
| U2 lists of one kind | `u02-list.yaml` | `tags := "alpha" "beta"`, `one := 1 r_eshape 7`, `none := 0 r_eshape 0`, `flags := 1 0 1 = 1` | Box Char, Int, Int, Bool |
| U3 a matrix | `u03-matrix.json` | `grid := 2 3 r_eshape 1 2 3 4 5 6` | Int |
| U4 ragged lists | `u04-ragged.json` | `r := (e_nclose 1 2 3) c_at (e_nclose 4 5) c_at e_nclose 0 r_eshape 0` | Box Int |
| U5 an object | `u05-object.toml` | `db := (("host", "x.local"), ("port", 5432), ("pool", ("size", 4)))` | a tuple of pairs |
| U6 a mixed list | `u06-mixed.json` | `pair := (1, "ab", 2.5)`, `numbers := (1, 2.5, 3)` | (Int, Char, Float) |
| U7 a table | `u07-table.toml` | `## table` then `idiom := (("name", ...), ("arity", 1 1 2), ...)` | columns |
| U8 missing fields | `u08-missing.json` | `("note", "x" "" ""), ("noteGiven", 1 0 0 = 1)` | a Bool column beside |
| U9 a dictionary | `u09-dict.json`, `--dict greeting` | `## dictionary` then `(("keys", ...), ("values", ...))` | two Box Char columns |
| U10 a tree | `u10-tree.json`, `--tree doc` | `## tree` then `(("kind", ...), ("parent", ...), ("key", ...), ("text", ...))` | the node columns |
| U11 a date | `u11-date.toml` | `release := "2026-12-03"` | Char |
| U12 null | `u12-null.json` | the null fields left out | |

`cases/settings.xtln` is the example of docs/xtln.md written by hand
(comments, a tuple across lines, `f_irst`, a table and a dictionary),
read and written back through every format (`xtln-settings`).

## What does not come back as it went

Every case above comes back exactly. These do not, by design:

- **null.** `.xtln` and TOML have none: a null field is left out, and a
  null in a list is refused, naming it. The round trip compares with
  the nulls dropped (U12).
- **A date in TOML** comes back from the other formats as a quoted
  string: `release = "2026-12-03"`.
- **Without a hint line**, a table reads back as an object of columns,
  a dictionary as an object with `keys` and `values`, and a tree as its
  node columns: the value is the same, the reading differs. The writer
  puts `## table` above every list of objects whose fields are scalars
  of one kind each, and `## dictionary` or `## tree` when told.
- **Lists that read back as objects.** A two-item list whose first item
  is a text, and a list of one-field objects that is not a table, are
  written as tuples of pairs, which XN7 reads as an object.
- **A one-item list** whose item is not a scalar or a vector cannot be
  written: X_eTaL has no one-part tuple.
- **Ints mixed with Floats** stay a tuple, `(1, 2.5, 3)`, so each item
  keeps its kind; a strand would make them all Floats.

## How the parsers work

The parsers are recursive: a function reads one value at a position
and returns the position after it and the table with the value's
nodes added. JSON's parser also reads TOML's inline values and YAML's
flow values: a key may be bare, `=` may stand for `:`, a string may be
single-quoted, and a bare word is classed as an Int, a Float, a Bool, a
null or else a string. YAML is first cut into lines with their indents,
`- key: v` split into `-` and an indented `key: v`, then read block by
block. `.xtln` is first cut into tokens (names, numbers, strings,
marks, ends of statements, doc lines); the parser then reads the
forms of XN6, counting a parenthesis's commas to tell a pair from a
tuple, and rebuilds a table, a dictionary or a tree from its columns
when a hint line says so.
