# All about functions

How X_eTaL functions take their arguments, how a line is grouped into
applications, what currying and partial application mean here, how
lambdas and named functions are written, and which form to prefer.
Every example runs: `demos/functions.xtl` holds the ones that give a
value, and three goldens pin them (`run-functions`, the output and the
types; `functions-errors`, the refusals; `functions-shapes`, what the
parser and the type checker make of a line). The rules are the
language's own, cited by their numbers in `docs/lang-choices.md` (F
functions, L lambdas, SC symbols, M bindings, T types).

This is the reference: what each form is and how it is read. Two
companions: `docs/function-design.md` is the design guide (which shape
to give a function you write, which form to define it in, and why the
less common forms exist), and `docs/combinators-macros-and-trains.md`
covers combinators and trains in depth. `docs/research9.pdf` is the
review this layout came from (archival; its last pages correct it).

Contents:

1. The short version
2. One argument or two? Both, in two different senses
3. Where the arguments go: how a line is read
4. How the checker knows: tokens first, types second
5. Symbols and named functions
6. Lambdas, from no argument to many
7. Named functions
8. Functions held in variables
9. Partial application
10. Functions that take functions: reduce, scan, each, table, inner, power
11. Composition: application, composition and partial application
12. Three or more arguments
13. Which form to use
14. Rare forms
15. Errors and what they mean
16. Seeing it for yourself

## 1. The short version

> An X_eTaL function takes one or two arguments: a right one, and
> sometimes a left one. A function that needs nothing takes `@`. Three
> or more values go together in one tuple. A two-argument function is
> curried: given its left argument alone it gives back a function
> waiting for the right one. Symbols such as `-` always take both
> sides, so negation is the named function `n_eg`. Lines are read from
> the right, with no precedence.

**One value, whatever its size.** An argument is one value: a number,
an array of a million numbers, a tuple of three arrays, or a function.
`1 2 3` is one value; so is `(1, 2, 3)`; so is `u:m_inus 10`, a
function still waiting for an argument. Once that is clear, "a
function receives a value and gives a value" covers every case.

**Three layers.** A line is written one way, means something, and is
checked by its types; keeping the three apart removes most confusion:

| Layer | Question | Answer in X_eTaL | Example |
| ----- | -------- | ---------------- | ------- |
| What you write | where do the arguments go? | at most one on the function's left, exactly one on its right (section 3) | `10 u:m_inus 3`, `n_eg 5`, `u:t_ri (1, 2, 3)` |
| What it means | how many applications? | one per value the function receives: `x f y` is f applied to x, and the result applied to y (F1) | `10 u:m_inus 3` is `(u:m_inus 10)` applied to 3 |
| What is checked | does it fit? | the types: `Int -> Int -> Int` takes an Int, then an Int (section 4) | `3 n_eg 5` is refused: `n_eg 3` is a number |

**Six shapes.** Every function is one of these, or a combination;
they are not six mechanisms, only values, functions and application:

| Shape | Definition | Call | Type |
| ----- | ---------- | ---- | ---- |
| needs nothing | `u:a_nswer := { @ -> 42 }` | `u:a_nswer @` | `Unit -> a` |
| one value | `u:d_ouble := { x -> x * 2 }` | `u:d_ouble 5` | `a -> a` |
| two values | `u:m_inus := { a b -> a - b }` | `10 u:m_inus 3` | `a -> a -> a` |
| one tuple | `u:t_ri := { (a, b, c) -> a + b * c }` | `u:t_ri (1, 2, 3)` | `(a, a, a) -> a` |
| gives a function | `u:m_inus` given one value | `from10 := u:m_inus 10` | `from10 : Int -> Int` |
| takes a function | `u:t_wice := { f_ x -> f_ f_ x }` | `'u:d_ouble u:t_wice 5` | `(a -> a) -> a -> a` |

(The types are shown without their constraints, `Num a =>`; `xetal
type demos/functions.xtl` prints them in full.)

## 2. One argument or two? Both, in two different senses

X_eTaL's documents say "every function takes one argument" (F1). That
is true of the types and of what a call means, and it is misleading
about what a call looks like.

| Sense | What is true | Example |
| ----- | ------------ | ------- |
| Types and meaning | Every function takes exactly one argument. A two-argument function takes its left argument and returns a function that takes the right one. | `'-` is `Int -> Int -> Int`, read `Int -> (Int -> Int)` |
| What you write | A call has two places for an argument, left and right: at most one value on the left, exactly one on the right. | `n_eg 5` (one), `3 - 2` (two) |
| No argument | Still one argument: the unit value `@` | `p_i @` |
| Three or more | Still one argument: a tuple, or more curried calls | `u:t_ri (1, 2, 3)` |

So explain it to newcomers with the second row first ("one or two
arguments, a right one and sometimes a left one") and keep "every
function takes one argument" for the types.

"Arity" means different things in those rows, so these documents
avoid the bare word and say which count they mean:

| Term | Means | `u:s_um3 := { a b c -> a + b + c }` |
| ---- | ----- | ----------------------------------- |
| written call | one function with its right argument and perhaps a left one | `1 u:s_um3 2` is one written call |
| application | a function value receiving one value | `1 u:s_um3 2` is two applications |
| parameters | the parameter patterns of a definition (a tuple pattern is one) | three |
| tuple size | the parts of one tuple value | `(1, 2, 3)` has three |
| partial application | an application whose result is a function waiting for more | `1 u:s_um3 2` |
| full application | enough applications to reach the value meant | `(1 u:s_um3 2)_ 3`, 6 |

## 3. Where the arguments go: how a line is read

One sentence covers it:

> Find a function word. Everything to its right is its right argument,
> to the end of the line or the closing parenthesis. The one value
> directly to its left, if there is one, is its left argument.

Applied from the right, it groups every line. `xetal fmt` prints the
grouping with every parenthesis written out:

```
xetal fmt -e "2 3 r_eshape r_ange 6 c_at 7"     (2 3 r_eshape (r_ange (6 c_at 7)))
xetal fmt -e "10 - 3 - 2"                       (10 - (3 - 2))
xetal fmt -e "'+ r_/ 2 * r_ange 4"              ('+ r_/ (2 * (r_ange 4)))
```

Drawn as boxes, the first:

```
 2 3  r_eshape  r_ange  6  c_at  7
                               +--+    c_at:     left 6,    right 7
                         +---------+
                +------------------+   r_ange:   no left,   right (6 c_at 7)
+----------------------------------+   r_eshape: left 2 3,  right (r_ange ...)
```

There is no precedence: `2 * 3 + 4` is `2 * (3 + 4)`, 14, and
`(2 * 3) + 4` is 10. `10 - 3 - 2` is 9.

**A function sits between its arguments: at most one on its left,
exactly one on its right.** It never takes two arguments from one side.
Values written side by side on one side are one value, an array (a
strand), so `u:p_ow 2 10` (with `u:p_ow := { b e -> b ^ e }`, section 7)
does not give `u:p_ow` a base and an exponent: it gives it one
argument, the array `2 10`, as its base, and the result is a function
still waiting for the exponent:

| Written | The arguments | Value |
| ------- | ------------- | ----- |
| `2 u:p_ow 10` | left 2 (the base), right 10 (the exponent) | 1024 |
| `(u:p_ow 2)_ 10` | 2 into the first parameter, then 10 | 1024 |
| `u:p_ow 2 10` | one: the array `2 10` as the base | a function |
| `(u:p_ow 2 10)_ 3` | the bases `2 10`, then the exponent 3 | 8 1000 (2^3 and 10^3) |
| `c_at 2 10` | one: the array `2 10`, as the left of `c_at` | a function |
| `2 c_at 10` | left 2, right 10 | 2 10 |

This is APL's arrangement, not Haskell's or C's: there `pow 2 10` and
`pow(2, 10)` put both arguments after the name. In X_eTaL two arguments
are always written around the function, `2 u:p_ow 10`.

A two-argument call is two applications, the left argument first:

```
 10 - 3

 step 1   +----------+
          | 10   -   |        - takes its left, 10: a function "10 minus ..."
          +----------+
 step 2   +------------------+
          | +------+         |
          | | 10 - |    3    |  that function takes 3: 7
          | +------+         |
          +------------------+
```

`X f Y` is `App(App(f, X), Y)` (F1). The machine evaluates `f`, then
`Y`, then `X` (right to left), but the left argument is the first one
the function receives.

Three different orders, then, and none contradicts another:

| Order | Rule | Example |
| ----- | ---- | ------- |
| grouping | from the right, no precedence | `10 - 3 - 2` is `10 - (3 - 2)`, 9 |
| evaluating the arguments | the right one first, then the left (E4) | `(p_rint! 1) + p_rint! 2` prints 2, then 1, then 3 |
| filling the parameters | the left argument fills the first parameter | `10 u:m_inus 3` binds `a` to 10, `b` to 3 |

## 4. How the checker knows: tokens first, types second

The parser never knows how many arguments a function takes. It groups
a line by how its tokens look, and only then does the type checker see
whether the count fits. Four stages:

| Stage | Decides | Uses | Example |
| ----- | ------- | ---- | ------- |
| Lexer | what each word is | its spelling and decoration only | `r_eshape` is a function (an underlined letter), `x` a value |
| Parser | the grouping: who is whose argument | the token classes and their positions, never a definition or a type | `3 n_eg 5` parses as `(n_eg 3 5)` |
| Desugaring (Core) | one application or two | whether a value stood on the left | `n_eg 5` is `(app #n_eg 5)`, `3 - 2` is `(app2 #- 3 2)` |
| Type checker | whether the count and kinds fit | each function's type (built-ins from the catalog, the rest inferred) | `3 n_eg 5`: `n_eg 3` is a number, which cannot take 5 |

What the lexer sees (rule 4 of the language: grammatical class comes
from tokens only):

| Looks like | Is |
| ---------- | -- |
| a name with an underlined letter: `r_ev`, `u:f_act` | a function word |
| a symbol: `+ - * / = <` | a function word, always two arguments |
| a plain name: `x`, `from10` | a value |
| numbers side by side, or strings side by side: `1 2 3` | one array (a strand) |
| `'r_ev`, `'+`, `'{ ... }` | a function as a value (quoted, F4) |
| `( ... )`, `@`, `(a, b)` | a value: a group, unit, a tuple |

Why it is built this way: an ambiguous line is never resolved by
guessing (language rule 3). Grouping depends only on how the tokens
look, so a person, an editor and the parser read a line the same way
without knowing any definition; only "is it the right number of
arguments?" needs the definitions, and that is a type error at a
place, never a different reading.

## 5. Symbols and named functions

| | Symbol (`+ - * / = <` ...) | Named function (`r_ev`, `r_eshape`, `a_mend` ...) |
| - | ---------------------------- | ---------------------------------------------- |
| Arity | always two | fixed per name: one or two |
| `x f y` | `3 - 2` is 1 | `2 3 r_eshape r_ange 6` |
| `f y`, nothing on the left | refused: `symbol-needs-left` (SC1) | one argument: applied (`n_eg 5` is -5); two arguments: a partial application that fills the left |
| A one-argument meaning | none; it has its own name (`n_eg`, not `- 5`) | the name itself |
| Passed as a value | quoted: `'-` | quoted: `'r_eshape` |
| Partial application | `('-)_ 10` | `r_eshape 2 3`, or `('r_eshape)_ 2 3` |

Why `- 3` is refused: under currying it would fill the left side and
mean "3 minus ...", while every reader sees negative three. APL's `-`
means both (it is "ambivalent"); X_eTaL gives each meaning one name
(F1). Negative three is the literal `-3` or `n_eg 3`.

The higher-order functions (reduce `r_/`, each `e_ach`, table
`t_able`) are ordinary curried functions, not a separate class (F7).
They take the function first, on the left, and the data last (F6):
`'+ r_/ 1 2 3` is 6, and `1 o_- 1 2 3` (rotate by 1) is `2 3 1`.
Section 10 shows how each of them takes its arguments.

## 6. Lambdas, from no argument to many

A lambda's parameter list is shorthand for nested one-argument lambdas
(L4): `{ a b c -> body }` is `{ a -> { b -> { c -> body } } }`, of
type `a -> b -> c -> result`. The parameters are the arrows of the
type's outer chain, and arguments fill them first to last. Count only
the outer chain: a parenthesized function type is one parameter, so
`'p_ower`, `(a -> a) -> Int -> a -> a`, has three (a function, a
count, the data) though it has four arrows. A call supplies them:

| Call | Fills |
| ---- | ----- |
| `f y` (nothing on the left) | `y`: the first parameter |
| `x f y` | `x`: the first parameter, then `y`: the second |
| `(...)_ z` | the next parameter, one at a time |

With nothing on the left, the right value fills the first parameter.
That is the rule people get wrong most often.

Each form, with its type and a call (all run in `demos/functions.xtl`):

| Lambda | Type | Call | Value |
| ------ | ---- | ---- | ----- |
| `{ @ -> 42 }` | `Unit -> a` | `{ @ -> 42 } @` | 42 |
| `{ _u -> 42 }` | `a -> b` | `{ _u -> 42 } 7` | 42 |
| `{ _r * 2 }` | `a -> a` | `{ _r * 2 } 5` | 10 |
| `{ x -> x * 2 }` | `a -> a` | `{ x -> x * 2 } 5` | 10 |
| `{ _l - _r }` | `a -> a -> a` | `10 { _l - _r } 3` | 7 |
| `{ a b -> a - b }` | `a -> a -> a` | `10 { a b -> a - b } 3` | 7 |
| `{ a b c -> a + b + c }` | `a -> a -> a -> a` | `(1 { a b c -> a + b + c } 2)_ 3` | 6 |
| `{ (a, b, c) -> a + b * c }` | `(a, a, a) -> a` | `{ (a, b, c) -> a + b * c } (1, 2, 3)` | 7 |
| `{ (a, b) c -> a + b * c }` | `(a, a) -> a -> a` | `(1, 2) { (a, b) c -> a + b * c } 3` | 7 |
| `{ x _u -> x + 1 }` | `a -> b -> a` | `5 { x _u -> x + 1 } 0` | 6 |
| `{ @ r -> r * 2 }` | `Unit -> a -> a` | `@ { @ r -> r * 2 } 5` | 10 |
| `{ f_ x -> f_ f_ x }` | `(a -> a) -> a -> a` | `'u:d_ouble u:t_wice 5` (named in section 7) | 20 |

The pieces:

- **`@`, no argument (L6).** A function that needs nothing takes the
  unit value. Its type starts `Unit ->`, and anything but `@` is
  refused: `{ @ -> 42 } 7` is `expected Unit, found a number`.
- **`_u`, an argument it ignores (L8).** Not the same as `@`: `_u`
  takes any value and never reads it (`a -> b`). Use it where a
  signature needs a parameter the body does not, as in
  `{ x _u -> x + 1 }`. `_u` in a body is an error (`bad-lambda-arg`,
  "name it to use it").
- **`_r` alone, one argument (L1).** Named for where the argument is
  written in a call, on the right. In a one-argument lambda it is the
  only parameter.
- **`_l` and `_r`, two arguments (L1).** `_l` is the first parameter
  (the left argument), `_r` the second. `_l` without `_r` is an error:
  a function with only a left argument could never be called, since
  a call always needs its right.
- **Named parameters (L4).** `{ a b -> ... }` is the same function as
  `{ _l - _r }` with readable names. Shorthand and named parameters do
  not mix in one lambda (L5).
- **A tuple pattern (TU3).** `{ (a, b, c) -> ... }` is one parameter,
  taken apart; `{ (a, b) c -> ... }` is a two-argument function whose
  left argument is a pair.
- **A function parameter (L4).** A parameter with an underline,
  `f_`, holds a function and is called directly, `f_ x`.

## 7. Named functions

A named function is a lambda given a function name:

```
u:a_nswer := { @ -> 42 }                     Unit -> a
u:d_ouble := { x -> x * 2 }                  a -> a
u:m_inus  := { a b -> a - b }                a -> a -> a
u:p_ow    := { b e -> b ^ e }                a -> a -> a
u:s_um3   := { a b c -> a + b + c }          a -> a -> a -> a
u:t_ri    := { (a, b, c) -> a + b * c }      (a, a, a) -> a
u:t_wice  := { f_ x -> f_ f_ x }             (a -> a) -> a -> a
u:f_act   := { n -> n < 2 ? 1; n * u:f_act n - 1 }
```

| Call | Value |
| ---- | ----- |
| `u:a_nswer @` | 42 |
| `u:d_ouble 5` | 10 |
| `10 u:m_inus 3` | 7 |
| `2 u:p_ow 10` | 1024 |
| `(1 u:s_um3 2)_ 3` | 6 |
| `u:t_ri (1, 2, 3)` | 7 |
| `'u:d_ouble u:t_wice 5` | 20 |
| `'u:d_ouble e_ach 1 2 3` | 2 4 6 |
| `u:f_act 5` | 120 |

The rules of the name:

- A top-level function has a namespace: `u:` (the program's), `h:` (a
  helper, private), or in a library `l:` (exported). A bare
  `d_ouble := ...` is refused (`bad-binding`).
- It is defined once (`duplicate-definition` otherwise).
- A `!` at the end marks an effect (`u:n_ow!`, as `p_rint!` is), not a
  name that changes (D237).
- It is generalized: `u:d_ouble` works on Int and Float alike.

Calling it is the same as calling a built-in: with nothing on its left
it takes its right argument, with a value on its left it is a
two-argument call, and it is quoted to be passed (`'u:d_ouble`).

## 8. Functions held in variables

A function is a value and can be held in a plain variable. The value
is the same as a named function's: `f := { x -> x * 2 }` and
`g := '{ x -> x * 2 }` both become `(letrec f (lam x ...))`; on the
right of `:=` a lambda is already a value, so the quote changes
nothing. What differs is the name, and so how it is written:

| | Function name `u:d_ouble` | Variable `f` |
| - | ------------------------- | ------------ |
| Looks like | a function word (underlined) | a value (plain) |
| Call it | `u:d_ouble 5` | `(f)_ 5` (F5) |
| `f 5` | - | refused: `adjacent-values` (two values side by side) |
| Pass it | `'u:d_ouble e_ach 1 2 3` (quoted) | `f e_ach 1 2 3` (as it is; `'f` is `bad-quote`) |
| Namespace | required (`u:`, `h:`, `l:`) | none allowed (`u:d := 5` is refused) |
| Exported by a library | yes, as `l:` | no |
| Defined | once | once, or changing if it ends in `!` |
| Recursion | `n * u:f_act n - 1` | `n * (k)_ n - 1` |
| Types | generalized | generalized when bound to a lambda literal and not changing |

Why two kinds of name: grouping comes from spelling alone (section 4).
If a plain name could be a function or a value depending on what it
holds, `f 5` could be a call or a strand of two values, and a reader
could not tell without its definition. So the underlined name is the
function word, and a value that happens to be a function is called
with `_`.

Each can be copied to the other: `v := u:d_ouble` then `(v)_ 4` is 8;
`u:t_wiceOf := f` then `u:t_wiceOf 4` is 8.

**Types of copies.** A variable bound to a lambda literal is
generalized (`f : Num a => a -> a`; `(f)_ 5` is 10 and `(f)_ 2.5` is
5.0). A variable bound to an existing function, `h := r_ev` or
`v := u:d_ouble`, is a value and is used at one type (`h : Int ->
Int`), as in ML (T6, D235).

**A variable that changes.** `c! := { x -> x * 2 }` may be bound again
(`c! := { x -> x + 1 }`; then `(c!)_ 5` is 6), and so it has one
type: `(c!)_ 5` then `(c!)_ 2.5` is `expected Int, found Float`
(D235). Without that rule, replacing the function could change its
type behind a use.

**Generalized is not dispatch.** A generalized function, `Num a => a
-> a`, is one definition the checker lets you use at several types:
`(f)_ 5` and `(f)_ 2.5` both work. This is static polymorphism
(parametric, with constraints such as `Num`), decided when the program
is checked. Nothing is chosen while the program runs, and there are no
classes, inheritance or dynamic types.

## 9. Partial application

Giving a function fewer arguments than it has parameters (the arrows
of its type's outer chain, section 6) gives back the rest, as a
function. Nothing special is needed:

| Expression | Is | Then |
| ---------- | -- | ---- |
| `r_eshape 2 3` | reshape to shape 2 3, waiting for the data | `(r_eshape 2 3)_ r_ange 6` is the 2 by 3 matrix 1 2 3 / 4 5 6 |
| `u:m_inus 10` | "10 minus ...", waiting for the right | `from10 := u:m_inus 10`, `(from10)_ 3` is 7 |
| `('-)_ 10` | "10 minus ..." from the symbol | `ten := ('-)_ 10`, `(ten)_ 4` is 6 |
| `r_/ '+` | sum, waiting for the data | `(r_/ '+)_ 1 2 3` is 6 |
| `1 u:s_um3 2` | waiting for the third argument | `(1 u:s_um3 2)_ 3` is 6 |
| `{ _l - _r } 10` | a lambda's partial application | a function |

Bound to names, the stages of one function, `u:p_ow := { b e -> b ^ e }`,
from no argument given to both:

| Binding | Holds | Type | Printed | Used |
| ------- | ----- | ---- | ------- | ---- |
| `x := u:p_ow` | the function, nothing given | `Int -> Int -> Int` | `<function>` | `2 (x)_ 10` is 1024; `((x)_ 2)_ 10` is 1024 |
| `y := u:p_ow 2` | the function with base 2 | `Int -> Int` | `<function>` | `(y)_ 10` is 1024 |
| `z := u:p_ow 2 10` | the function with two bases, the array `2 10` | `Int -> Int` | `<function>` | `(z)_ 3` is 8 1000 |
| `a := 2 u:p_ow 10` | the number | `Int` | 1024 | `a + 1` is 1025 |

`y` and `z` have the same type and still differ: a type says what an
array's items are, not how many there are, so `(y)_ 3` is 8 and
`(z)_ 3` is 8 1000. A function in a variable is called with `_`, and
may still take a left argument: `2 (x)_ 10` is `2 u:p_ow 10`.

Two things to remember. With nothing on the left, the value fills the
first parameter: `u:m_inus 10` is "10 minus", not "minus 10". And a
symbol cannot be partially applied by writing it with one side
(`- 10`, `2 -`): quote it and apply it, `('-)_ 10`, or write a lambda
(`{ _r - 10 }` is "minus 10").

## 10. Functions that take functions: reduce, scan, each, table, inner, power

Every built-in that takes a function takes it first (F6), and a quoted
function written directly left of its name binds to it before anything
else (F8): `'+ r_/` is one function, "sum". What that pair still needs
is what is left of the built-in's type after its first arrow, and that
is what decides the call, including what the left side means:

| Built-in | Type | Arguments | Usual call | Value | The left side is |
| -------- | ---- | --------- | ---------- | ----- | ---------------- |
| reduce `r_/` | `(a -> a -> a) -> a -> a` | 2: function, data | `'+ r_/ 1 2 3` | 6 | nothing |
| scan `s_\` | `(a -> a -> a) -> a -> a` | 2: function, data | `'+ s_\ 1 2 3` | 1 3 6 | nothing |
| each `e_ach` | `(a -> b) -> a -> b` | 2: function, data; one more if the function takes two | `'n_eg e_ach 1 3 2`; `1 2 3 '+ e_ach 10 20 30` | -1 -3 -2; 11 22 33 | nothing, or a second array of data |
| table `t_able` | `(a -> b -> c) -> a -> b -> c` | 3: function, left data, right data | `1 2 3 '* t_able 1 2` | the 3 by 2 table 1 2 / 2 4 / 3 6 | data, and required |
| inner `i_nner` | `(a -> b -> c) -> (c -> c -> c) -> a -> b -> c` | 4: two functions, left data, right data | `1 2 '+ '* i_nner 3 4` | 11 (1 * 3 + 2 * 4) | data, and required |
| power `p_ower` | `(a -> a) -> Int -> a -> a` | 3: function, count, data | `3 '{ _r * 2 } p_ower 1` | 8 (1 doubled 3 times) | the count, not data |

The pair's own type shows what is left to give:

```
'+ r_/            : Int -> Int              one more: the data
'+ e_ach          : Int -> Int -> Int       two more: each with a two-argument function pairs items
'* t_able         : Int -> Int -> Int       two more: left and right data
'+ '* i_nner      : Int -> Int -> Int       two more: left and right data
'{ _r * 2 } p_ower : Int -> Int -> Int      two more: the count, then the data
```

Drawn as boxes, each and power, the two that are most often confused:

```
 +-------------------------+  +-------+
 | '{ _r * 2 }   e_ach     |  | 1 2 3 |          2 4 6
 +-------------------------+  +-------+
   the operand binds first      right: the data
   = "double each"

 +-------+  +--------------+  +----------+
 | 1 2 3 |  | '+   e_ach   |  | 10 20 30 |       11 22 33
 +-------+  +--------------+  +----------+
   left: data   "add each"      right: data

 +---+  +------------------------+  +---+
 | 3 |  | '{ _r * 2 }   p_ower   |  | 1 |        8
 +---+  +------------------------+  +---+
 left:    the operand binds first      right: the data
 count    = "double, repeated"
```

Each's own type has two arguments (the catalog says so; "dyadic each
by currying"), but the function it makes takes as many arguments as
the function given to it: one for `'n_eg`, two for `'+`, since `b` in
its type may itself be a function. Power always takes three, and its
left argument is how many times, an Int.

With two operands (inner), the one nearest the name binds first (F9):
in `'+ '* i_nner`, `'*` combines the pairs and `'+` sums them, read
in APL's order at the use site (APL's `+.x`). The Core shows the
order: `(app2 (app (app #i_nner #*) #+) (array 1 2) (array 3 4))`.

Things to watch:

- **Power with nothing on its left fills the count, not the data**
  (with nothing on the left, the right value fills the next
  parameter): `'{ _r * 2 } p_ower 1` is a function, "double once",
  still waiting for the data; `('{ _r * 2 } p_ower 1)_ 5` is 10. Write
  the count on the left.
- **Leaving off the data is an error, not a partial application:**
  `3 '{ _r * 2 } p_ower` and `1 2 3 '+ e_ach` are `missing-argument`.
  To hold one ready, leave out the left instead:
  `('{ _r * 2 } p_ower 3)_ 1` is 8.
- **Count the arguments of each's function.** `'+ e_ach 1 2 3` has no
  left, so it is a function, not a sum; a sum is `'+ r_/ 1 2 3`.
- **Table and inner need both sides.** `'* t_able 1 2` is a function
  still waiting.

`xetal lint` reports each of these as `missing-left` (on by default,
in the suspicious group; `xetal lint --explain missing-left`), except
where the partial application is clearly meant: applied at once with
`_`, bound to a name, or given as another built-in's operand.

Shorter forms: power with a literal count is a superscript on a named
function, `n_eg^3 5` (-5) or `u:d_ouble^3 1` (8). Rarer forms: the
built-in written first as an ordinary function, `r_/ '+` or
`e_ach '{ _r * 2 }`, applied later with `_`
(`(r_/ '+)_ 1 2 3` is 6, `(e_ach '{ _r * 2 })_ 1 2 3` is 2 4 6); and a
pair held in a variable, `s := '+ r_/` then `(s)_ 1 2 3`.

## 11. Composition: application, composition and partial application

Four things look alike and are not:

| | What it makes | Example | Value |
| - | ------------- | ------- | ----- |
| application | a value from a value | `u:d_ouble 5` | 10 |
| nested application | a value, several functions applied at once | `n_eg u:d_ouble 5` | -10 |
| composition | a new function from functions, nothing applied yet | `u:n_egDouble := [n_eg u:d_ouble]` | `u:n_egDouble 5` is -10 |
| partial application | a new function from a function and some of its arguments | `from10 := u:m_inus 10` | `(from10)_ 3` is 7 |

Composition is written three ways:

| Way | Example | When |
| --- | ------- | ---- |
| a train (atop) | `[n_eg u:d_ouble] 5`, `u:n_egDouble := [n_eg u:d_ouble]` | the usual way: terse, built in, nothing extra at run time (TR2) |
| a lambda | `{ x -> n_eg u:d_ouble x }` | when the body does more than chain functions |
| the built-in `c_ompose` | `'n_eg 'u:d_ouble c_ompose 5` | when the functions are values: passed in, chosen at run time |
| the built-in `t_hen` | `'u:d_ouble 'n_eg t_hen 5` | the same, written in pipeline order: the left function first |

The first three apply the right-hand function first and the left-hand one
to its result: `n_eg` after `u:d_ouble`, as the nested application
`n_eg u:d_ouble 5` reads. For the other order, write the two the other
way round: `[u:d_ouble n_eg] 5` is `u:d_ouble n_eg 5`, also -10 here
(but `[u:i_nc u:d_ouble] 5` is 11 and `[u:d_ouble u:i_nc] 5` is 12
for `u:i_nc := { x -> x + 1 }`).

`t_hen` is the one written the other way: `'f 'g t_hen x` is `g f x`,
f then g, as a pipeline reads (Haskell's `>>>`, F#'s `>>`). `'u:d_ouble
'n_eg t_hen 5` is -10 too, and `'u:d_ouble 'u:i_nc t_hen 5` is 11.
Given one operand, `'n_eg t_hen` is "then n_eg": a function waiting
for the one to apply first.

Two notes on order:

- `c_ompose` given a function on its right, `('f c_ompose 'g)_ x`,
  applies `f` first (it fills the first parameter), the opposite of the
  operand form `'f 'g c_ompose x`, where the operand nearest the name
  binds first (F9). Both are calls of the same function; only the
  order the functions arrive in differs. Write both functions as
  operands. The lint `operand-on-right` warns on the other spelling,
  on `t_hen` and `i_nner` too (`('f t_hen 'g)_ x` is `f g x`, the
  reverse of `'f 'g t_hen x`); where it is meant, `# lint: allow
  operand-on-right` on the line, or `xetal lint -A operand-on-right`.
- `c_ompose` and `t_hen` take the same functions in opposite orders:
  `'f 'g c_ompose x` is `f g x`, `'f 'g t_hen x` is `g f x`. The
  library's birds read as `c_ompose` does (the Bluebird, `c:B_`) or
  name the other order (the Queer Bird, `c:Q_`, as `t_hen`).

A written expression reads right to left, `n_eg u:d_ouble 5`, while
its data flows from 5 through `u:d_ouble` to `n_eg`; drawn as a
pipeline the same expression reads left to right:

```
 n_eg u:d_ouble 5          5 --> u:d_ouble --> 10 --> n_eg --> -10
```

Trains have more shapes (forks `[f g h] x`, a value on the left of a
fork, the one-element commute `[f]`), and the library
`lib/Combinators.xtl` has the rest of Smullyan's birds:
`docs/combinators-macros-and-trains.md`.

## 12. Three or more arguments

A call has two places for arguments, so a third needs another
application. Three ways, in order of preference (more in
`docs/several-arguments.md`):

| Way | Definition | Call | When |
| --- | ---------- | ---- | ---- |
| One tuple | `{ (a, b, c) -> ... }` | `u:t_ri (1, 2, 3)` | the normal way: the style guide passes three or more arguments as a tuple |
| A tuple on one side | `{ (a, b) c -> ... }`, like `a_mend` | `(1, 2) f 3`, `v a_mend (2, 9)` | when one argument is the main data and the rest describe what to do to it |
| Curried | `{ a b c -> ... }` | `(1 u:s_um3 2)_ 3` | when you want partial application of the first ones; it nests one level per extra argument |

## 13. Which form to use

The forms below are all correct; the choice is between terse and
explicit, and between the common and the rare. A rough guide (for
designing a function's interface, curried, tuple or configuration and
data, see `docs/function-design.md`):

| You want | Prefer | Why | Also correct, used less |
| -------- | ------ | --- | ----------------------- |
| a one-off function of one argument, short body | `{ _r * 2 }` | terse, and `_r` says where the argument comes from | `{ x -> x * 2 }` when the body is longer or the name helps |
| a one-off function of two arguments | `{ _l - _r }` | terse; reads like the infix call it replaces | `{ a b -> a - b }` when the names carry meaning |
| a function you call more than once | a named function, `u:d_ouble := { x -> x * 2 }` | a name documents it (with a `##` comment), it is called like a built-in, and a library can export it | a variable `f := { ... }` |
| a function of no argument | `{ @ -> ... }`, called `u:f! @` | `@` is a contract: nothing goes in | - |
| a parameter you do not use | `_u` | says so, and the unused-binding lint stays quiet | a named parameter you never read (the lint reports it) |
| three or more arguments | a tuple, `{ (a, b, c) -> ... }` | one call, no nesting, the parts named | curried `{ a b c -> ... }` |
| negation | `n_eg x`, or the literal `-3` | `-` always needs a left | - |
| a function passed to another | quoted: `'+ r_/ v`, `'u:d_ouble e_ach v` | the quote says "the function, not its result" | a variable holding it, passed as it is |
| to map a function over an array | `'f e_ach v` | the each pair reads "f each" | `(e_ach f)_ v` |
| to repeat a function | `n 'f p_ower x`, or `f_^3 x` with a literal count and a named function | the count is on the left, plainly | a loop by recursion |
| a function chosen at run time, or kept half applied | a variable, `from10 := u:m_inus 10` | a variable is the way to hold a value | - |
| readability of a long line | parentheses where the right-to-left reading is not obvious | explicit beats clever | `xetal fmt` to check the reading |

Terse versus explicit, in general:

- **Terse** (`_r`, `_l`, symbols, curried calls, no parentheses) suits
  short expressions that read at a glance, the array style the
  language is built for.
- **Explicit** (named parameters, a named function with a `##`
  comment, a tuple of named parts, parentheses) suits anything a
  reader must stop to work out, anything called from several places,
  and anything in a library.

## 14. Rare forms

Correct, tested, and seldom needed. Reach for them when the common
form does not fit.

| Form | Example | What it is for |
| ---- | ------- | -------------- |
| a quoted symbol applied | `('-)_ 10` | a partial application of a symbol (a lambda reads better: `{ 10 - _r }`) |
| a quoted function applied | `('r_eshape)_ 2 3` | the same as `r_eshape 2 3`; useful only when the function is chosen as a value |
| curried calls past two arguments | `(1 u:s_um3 2)_ 3` | partial application of a three-argument function; prefer a tuple |
| a quote on the right of `:=` | `g := '{ x -> x * 2 }` | the same as without the quote |
| a variable given a function name | `u:t_wiceOf := f` | to call a held function by juxtaposition; note it is used at one type |
| a built-in held in a variable | `h := r_ev` | choosing a built-in at run time |
| a changing variable holding a function | `c! := { ... }` then `c! := { ... }` | swapping behavior, a strategy chosen at run time (an activation function, a scoring rule); one type only |
| composition with a function on its right | `('n_eg c_ompose 'a_bs)_ -5` | applies its first function first, the opposite of the operand form; the `operand-on-right` lint warns; write both as operands |
| `@` among named parameters | `{ @ r -> r * 2 }`, called `@ f 5` | a two-argument function whose left side takes nothing: how a macro's empty side is written (L6) |
| `_u` among parameters | `{ x _u -> x + 1 }` | a signature needs a second argument the body ignores (the K combinator) |
| a higher-order built-in written first | `r_/ '+`, `e_ach '{ _r * 2 }` | the same function as the quoted-operand form, built where it reads better as a call |
| power partly applied | `('f p_ower 3)_ x` | a repeat held ready for its data |
| recursion through a variable | `k := { n -> ... (k)_ n - 1 }` | when the function must be a value; a named function reads better |

Macros (`u_se<`, `t_ry<`, names ending in `<`) are not covered here:
they run when the program is compiled, take source text (strings) on
both sides, and expand into ordinary code (`docs/user-macro-design.md`).

## 15. Errors and what they mean

| Source | Error | Meaning |
| ------ | ----- | ------- |
| `- 3`, `+/ 1 2 3` | `symbol-needs-left` | a symbol with nothing on its left; negate with `n_eg`, reduce with `'+ r_/` |
| `2 -`, `2 n_eg` | `missing-argument` | a function with nothing on its right; to pass it as a value, quote it |
| `3 '{ _r * 2 } p_ower`, `1 2 3 '+ e_ach` | `missing-argument` | the data on the right is missing; leave out the left instead to hold a partial application |
| `p_ower 3`, `3 p_ower 1` | `type-mismatch`: expected `a -> a` | power takes its function first, quoted, directly left of its name |
| `u:p_ow 2 10` printing `<function>` | (no error) | `2 10` is one array, the base; write `2 u:p_ow 10` |
| `x 10`, with `x` holding a function | `adjacent-values` | call a variable with `_`: `(x)_ 10` |
| `{ _r * 2 } e_ach 1 2 3` | `type-mismatch`: expected `a -> b`, found a number | an unquoted lambda is applied; quote a function given to a function: `'{ _r * 2 } e_ach 1 2 3` |
| `3 n_eg 5` | `type-mismatch`: expected a number, found `a -> b` | a one-argument function given a left argument |
| `p_i 5`, `{ @ -> 42 } 7` | `type-mismatch`: expected Unit | a function of no argument takes only `@` |
| `3 { _r * 2 } 5` | `type-mismatch` | a one-argument lambda given a left argument |
| `{ _l }` | `bad-lambda` | `_l` needs `_r`; or name the parameters |
| `{ _u + 1 }` | `bad-lambda-arg` | `_u` is never read; name the parameter to use it |
| `d_ouble := ...` | `bad-binding` | a top-level function needs `u:` or `h:` |
| `u:d := 5` | `bad-binding` | a plain variable takes no namespace |
| `f 5`, with `f` a variable | `adjacent-values` | two values side by side; call it `(f)_ 5` |
| `'f`, with `f` a variable | `bad-quote` | a variable is already a value; pass `f` as it is |
| a function name defined twice | `duplicate-definition` | function names are defined once |
| `(c!)_ 5` then `(c!)_ 2.5` | `type-mismatch`: expected Int, found Float | a changing variable has one type |
| `4 s_elect 1 2 3`, `4 t_akeExact 1 2 3` | `index` (run time; `index-out-of-range` from `xetal lint` when the lint can see the length) | a position or cut past the end; index with `s_elect`, cut with `t_akeExact` and `d_ropExact`, test data's indices with `i_nBounds?`, and the last item is `(t_ally v) s_elect v`. Plain `t_ake` and `d_rop` pad and empty instead, as in APL |

## 16. Seeing it for yourself

| Command | Shows | Example output |
| ------- | ----- | -------------- |
| `xetal lex -e "2 3 r_eshape r_ange 6"` | what each word is | `Num(2) Num(3) Func(r_eshape) Func(r_ange) Num(6)` |
| `xetal fmt -e "10 - 3 - 2"` | the grouping, every parenthesis written | `(10 - (3 - 2))` |
| `xetal parse -e "3 n_eg 5"` | the parse, before any type | `(n_eg 3 5)` |
| `xetal core -e "3 - 2"` | one application or two | `(eval (app2 #- 3 2))` |
| `xetal core -e "{ a b c -> a + b + c }"` | parameters as nested lambdas | `(lam a (lam b (lam c ...)))` |
| `xetal type -e "'r_eshape"` | how many parameters: the arrows of the outer chain | `Any a => Int -> a -> a` |
| `xetal type -e "'p_ower"` | a function as a parameter is one parameter | `Any a => (a -> a) -> Int -> a -> a` |
| `xetal type -e "r_eshape 2 3"` | what a partial application leaves | `Any a => a -> a` |
| `xetal type demos/functions.xtl` | every definition's type | `u:m_inus : Num a => a -> a -> a` |

To read a line you are unsure of: `xetal fmt` for the grouping, then
`xetal type` for whether the arguments fit.
