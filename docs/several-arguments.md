# Calling a function of several arguments

(For arguments, application and currying in general, see
`docs/all-about-functions.md`; for which interface to give a function
you write, `docs/function-design.md`.)

An X_eTaL function is built of one-argument functions: two-argument
use is currying, `x f y` is `(f x) y`. A call is written with at most
one argument on a function's left and exactly one on its right, and
values side by side on one side are one array, never several arguments
(`u:f_ 1 2 3 4` gives `u:f_` one argument, the array `1 2 3 4`). So a
function of more arguments is called one argument at a time, each
further argument passed to the function the call so far gives.

Four ways follow. Two are one function called two ways (written out,
or by a macro that writes the same calls); the other two are different
functions, with a different interface (a tuple; settings and data).
`demos/apply.xtl` runs all four (each prints 4321), and the golden
`run-apply` pins its output and its expansion. The function used here:

```
u:f_ := { a b c d -> a + (10 * b) + (100 * c) + 1000 * d }
```

## 1. Written out

```
((1 u:f_ 2)_ 3)_ 4
```

`(1 u:f_ 2)` is the function still waiting for `c`; the `_` touching
its `)` applies it (rule F5), and so on for `d`. This is the core
syntax, and it shows exactly what happens. It nests one level for each
argument after the second, which gets hard to read past three or four
arguments. Stopping early is a partial application:
`u:f_irstThree := (1 u:f_ 2)_ 3` is the function waiting for `d`.

## 2. A macro writes the chain

```
"ap:" u_se< "Apply"
c"u:f_" ap:a_pply< c"1; 2; 3; 4"
```

`userlibs/Apply.xtlm` is a macro library of your own (in the live demo,
`Apply.xtlm` among your files). Its `ap:a_pply<` takes the function on
its left and the arguments on its right, separated by `;` (a space
between values would make them one array), and writes the written-out
chain when the program is expanded; `xetal expand` shows it:

```
(((1) u:f_ (2))_ (3))_ (4)
```

Both of its sides are code (`## takes: code code`), so a plain string
there is the `string-kind` warning and a code string's errors are
placed inside it before it expands. An argument may be any expression;
one argument is a plain call; none is refused at the call. It is a
demonstration of what a macro can write: the program it leaves behind
is the written-out form.

## 3. A tuple: the idiom

```
u:g_ := { (a, b, c, d) -> a + (10 * b) + (100 * c) + 1000 * d }
u:g_ (1, 2, 3, 4)
```

The function takes one tuple and names its parts in a pattern (TU3).
One call and no nesting; a tuple of the wrong size is a type error
before the program runs (TU5).

## 4. Settings and data: a tuple on the left

```
u:h_ := { (b, c, d) a -> a + (10 * b) + (100 * c) + 1000 * d }
(2, 3, 4) u:h_ 1
```

When one value is the data and the rest say what to do with it, the
rest go in a tuple on the left and the data on the right, as the
built-ins do (`2 3 r_eshape v`). One infix call, and given its tuple
alone the function waits for the data: `u:a_dd432 := u:h_ (2, 3, 4)`
then `u:a_dd432 1` is 4321. `docs/function-design.md`, section 3,
compares the interfaces.

## Which to use

| | Written out | The macro | A tuple | Settings and data |
| - | ----------- | --------- | ------- | ----------------- |
| The function | curried, `{ a b c d -> ... }` | the same function | another: `{ (a, b, c, d) -> ... }` | another: `{ (b, c, d) a -> ... }` |
| Nesting | one level per argument after the second | none in the source; the expansion nests | none | none |
| Partial application | yes: stop early | yes: fewer arguments | no: a tuple comes whole | yes: the settings, waiting for the data |
| Checked by the types | yes | yes, after expansion | yes, with the size | yes, with the size |
| Needs | nothing | an import | the function written to take a tuple | the function written to take one |
| Best for | two arguments, or currying on purpose | showing what macros can do | three or more values, none of them "the data" | a transform of data under settings |

The convention (docs/lang-choices.md, section 16): two arguments are
written `x f y`; a function of three or more takes a tuple, on the
left when the data stands apart from it.
