# Designing functions

`docs/all-about-functions.md` says what each form of function is and
how a line is read. This guide is about choosing: which shape to give
a function you write, which form to define it in, and why the language
has the less common forms at all. Every example runs:
`demos/function-design.xtl` holds them, and the golden
`run-function-design` pins its output and types.

Contents:

1. Two decisions, made separately
2. Choosing the interface
3. Curried, tuple, or settings and data
4. Choosing the definition form
5. Practices
6. Why the less common forms exist
7. Compared with APL, Haskell and Rust

## 1. Two decisions, made separately

Writing a function means deciding two things, and they do not depend
on each other:

| Decision | Question | Choices |
| -------- | -------- | ------- |
| the interface | what does it receive, and how is it called? | nothing, one value, two values, a tuple, settings and data, curried stages (section 2) |
| the binding | who uses it, and is it named? | a lambda in place, a `u:`, `h:` or `l:` name, a variable, a variable that changes, a macro (section 4) |

A named library function with a tuple interface, and a one-off lambda
with a tuple interface, share the first decision and differ in the
second.

## 2. Choosing the interface

Ask what the function needs, in this order, and take the first line
that fits:

```
What does the function need?

  nothing ............................ { @ -> ... }            u:f_ @
  one value (a number, an array) ..... { x -> ... }            u:f_ x
  two values with plain roles ........ { a b -> ... }          a u:f_ b
  settings, then the data they act on  { (lo, hi) x -> ... }   (lo, hi) u:f_ x
  three or more, given together ...... { (a, b, c) -> ... }    u:f_ (a, b, c)
  some given early, the rest later ... { a b c -> ... }        ((a u:f_ b)_ c)
```

One value includes a large one: an image, a table, a matrix are each
one value, so a function of "the data" is a one-value function however
much data there is.

## 3. Curried, tuple, or settings and data

Three ways to give a function three things, here a clamp of the values
`x` between `lo` and `hi`:

| Interface | Definition | Call |
| --------- | ---------- | ---- |
| curried | `{ lo hi x -> hi m_in lo m_ax x }` | `(0 u:c_lamp 10)_ -5 3 15` |
| one tuple | `{ (lo, hi, x) -> hi m_in lo m_ax x }` | `u:c_lamp (0, 10, -5 3 15)` |
| settings and data | `{ (lo, hi) x -> hi m_in lo m_ax x }` | `(0, 10) u:c_lamp -5 3 15` |

All three give `0 3 10`. They are different interfaces, not spellings
of one:

| | Curried | One tuple | Settings and data |
| - | ------- | --------- | ----------------- |
| a call reads | nested, one `_` per value past two | one call | one infix call |
| roles of the values | by position only | named in the definition, by position in the call | settings on the left, data on the right |
| given part now, the rest later | each value in turn | no: all at once | the settings: `u:c_lamp (0, 255)` waits for the data |
| applications | one per value | one | two |
| use it when | staged configuration is the point | the values belong together and none is "the data" | the function transforms data under settings |

The settings-and-data shape is the one to reach for first when a
function transforms data. Given its settings alone it is a ready-made
transform, held in a variable or a name:

```
byte := u:c_lamp (0, 255)                     (byte)_ 300 -4 17      is 255 0 17
u:t_oUnit := u:c_lamp (0.0, 1.0)              u:t_oUnit -0.5 0.25 2.0   is 0.0 0.25 1.0
```

The built-ins are designed the same way: what to do on the left, the
data on the right (`2 t_ake v`, `2 3 r_eshape v`, `n 'f p_ower x`).
`a_mend` is the other way round, for a reason: in `v a_mend (2, 9)`
the array it changes is on the left, since that is the value being
worked on (and `v! := v! a_mend (2, 9)` changes it in place), and the
change is a tuple on the right.

## 4. Choosing the definition form

| Use | Define it as | Why |
| --- | ------------ | --- |
| a short, one-off function | a lambda with `_r` (and `_l`): `'{ _r * 2 } e_ach v` | terse; reads like the call it replaces |
| a longer one-off function | a lambda with named parameters: `{ total count -> 100 * total / count }` | the names say the roles |
| logic used more than once in a program | a named function, `u:a_verage := { ... }`, with a `##` comment | called like a built-in, documented, typed once |
| a helper of a library, not exported | `h:name` | private to the file |
| what a library exports | `l:name` | the library's interface |
| a function chosen, built or half applied while running | a variable: `byte := u:c_lamp (0, 255)` | a variable holds any value, a function too |
| behavior swapped while running | a variable that changes: `score! := ...` | one type for all its values (D235) |
| new notation, checked when compiled | a macro (`name<`), `docs/user-macro-design.md` | only where a function cannot do it |

The interface and the form combine freely: a settings-and-data
function can be a `u:` name, an `l:` export or a lambda.

## 5. Practices

- **Name what is reused.** A function called from more than one place,
  and every library export, is a named function with a `##` comment
  and parameter names that say their roles.
- **Keep `_r` and `_l` local.** They suit a lambda read at a glance;
  in a definition someone else will read, name the parameters.
- **Put the data last.** Settings, counts and functions on the left,
  the data on the right, as the built-ins do; the function then half
  applies to a reusable transform.
- **Use a tuple for values that go together**, three or more always
  (the style guide), and two when neither is the data.
- **Curry on purpose**, when giving the first values early is the
  point, not to avoid a tuple.
- **Compose with a train**, `[f g]`, before reaching for a lambda or
  `c_ompose` (`docs/all-about-functions.md`, section 11). For functions
  held in values, pick by how the line should read: `'f 'g c_ompose`
  is f after g, as `[f g]`; `'f 'g t_hen` is f then g, a pipeline.
  Write both as operands, never one on the right.
- **Hold functions in plain variables; change one only to swap
  behavior.** A `!` variable keeps one type.
- **Parenthesize a long line** where the right-to-left reading is not
  obvious, and check it with `xetal fmt`.
- **Let the types document higher-order functions**: `xetal type`
  shows what each parameter is, and a `##` comment says it in words.
- **Macros stay optional.** An ordinary call never needs one.

## 6. Why the less common forms exist

Each form below answers one problem; it is not an equal alternative to
the common form.

| Form | The problem it answers | Use it when |
| ---- | ---------------------- | ----------- |
| `(f)_ x` for a variable | grouping comes from spelling alone (section 4 of the reference): a plain name is a value, so `f 5` would be two values side by side; `_` says "apply this value" | calling a function held in a variable |
| `'f`, a quoted function | an unquoted function word is applied at once; the quote says "the function itself" | giving a function to a function |
| `n_eg`, not `- 5` | a curried `-` given one value would be "5 minus ...", not "minus 5"; so symbols always take both sides and negation has its own name | negating |
| `{ @ -> ... }` and `@` | every function receives a value; `@` is the value that carries nothing, so "no input" is a contract the checker sees | a function of no input, or a side of one that takes nothing |
| `_u` | a signature may need a value the body ignores (a callback given an index it does not use) | keeping an interface while ignoring a part |
| `('-)_ 10` | partially applying a symbol, which cannot be written with one side | rarely; `{ 10 - _r }` reads better |
| `(1 u:s_um3 2)_ 3` | a curried function past two values needs another application | staged configuration; otherwise a tuple |
| `score! := ...` twice | behavior chosen while running without classes or dispatch | a strategy: an activation function, a scoring rule |
| `u:f_ := f` | a held function given a function word, so it is called by juxtaposition | adapting a value to ordinary calls (used at one type) |
| `ap:a_pply<` | writing a long curried call without nesting (`docs/several-arguments.md`) | a demonstration of macros; it means the same as the nested call |

## 7. Compared with APL, Haskell and Rust

X_eTaL writes calls as APL does and means them as Haskell does, with
types checked as strictly as Rust's:

| Idea | X_eTaL | APL | Haskell | Rust |
| ---- | ------ | --- | ------- | ---- |
| one argument | `u:f_ y` | `f Y` | `f y` | `f(y)` |
| two arguments | `x u:f_ y` | `X f Y` | `f x y` | `f(x, y)` |
| three or more | a tuple, `u:f_ (a, b, c)` | packed into one array | `f a b c` | `f(a, b, c)` |
| partial application | `u:f_ x`, built in | binding with the jot operator | `f x`, built in | a closure, `move \|y\| f(x, y)` |
| implicit arguments | `_l`, `_r` | alpha and omega in a dfn | none | none |
| a function as a value | `'u:f_`, a variable | an operand | the name | the name, or a closure |
| composition | `[f g]`, `c_ompose` | atop, jot | `f . g` | a closure, `\|x\| f(g(x))` |
| composition, pipeline order | `'f 'g t_hen` | jot with the two functions swapped | `f >>> g` | a closure, `\|x\| g(f(x))` |
| an ignored parameter | `_u` | none | `_` | `_` |
| no information | `@` | none (niladic functions) | `()` | `()` |
| negation | `n_eg x` | `- Y` | `negate x` | `-x` |

The affinities are of ideas, not of implementation: each language has
its own scope, typing and evaluation rules.
