# Built-in functions

Every built-in function, what it does and how it is used. Each
example is shown as in a session, the code indented six spaces
and its result under it; every one was run by `xetal`
(`scripts/reference.py` writes this page from
`docs/reference/builtins.ref` and the built-in catalog, and the
gate checks it is current). The examples use three arrays:

```
      v := 3 1 2
      M := 2 3 r_eshape r_ange 6
      N := 2 3 r_eshape 3 1 2 6 4 5
```

`M` has two rows, 1 2 3 and 4 5 6: axis 1 (down the rows) has
length 2, axis 2 (along a row) length 3. A subscript after a
function's name picks the axis it works along: `'+ r_/ M` works
along axis 1, the default; `'+ r_/_1 M` writes that axis out; and
`'+ r_/_2 M` works along axis 2 instead.

`xetal doc` documents programs and libraries the same way: each
definition with its type, its `##` doc comment and `## >>`
examples, its source drawn decorated and every name linked, the
built-ins among them (`xetal doc --out DIR FILE` writes the site;
`xetal doc --test FILE` runs the examples). The standard
libraries' site is at
https://softwarewrighter.github.io/X_eTaL/doc/ (`just doc`).

## Arithmetic

Arithmetic works item by item on arrays of any shape; a single number
on either side extends to every item of the other. Int and Float mix
as the literals allow; division always gives a Float. A Float
literal may have an exponent, written touching the digits: `1.5e-7`,
`6.02e23`, `2E3` (always a Float).

### `+`

`Num a => a -> a -> a`, two arguments.

Plus.

```
      1 + 2
3
      1 2 3 + 10
11 12 13
      M + 100
101 102 103
104 105 106
```

### `-`

`Num a => a -> a -> a`, two arguments.

Minus. Written spaced (`3 - 1`): a minus touching a number makes it
negative.

```
      10 - 3
7
      v - 1
2 0 1
```

### `*`

`Num a => a -> a -> a`, two arguments.

Times, drawn as the times sign.

```
      6 * 7
42
      v * v
9 1 4
```

### `/`

`Num a => a -> a -> Float`, two arguments.

Divide, drawn as the division sign; the result is a Float.

```
      7 / 2
3.5
      1 2 3 / 2
0.5 1.0 1.5
```

### `^`

`Num a => a -> a -> a`, two arguments.

Power, spaced: `x ^ n`. An exponent written touching a value (`x^2`)
is a literal superscript instead; touching a function it is function
power (see p_ower).

```
      2 ^ 10
1024
      v ^ 2
9 1 4
```

### `m_ax`

`Num a => a -> a -> a`, two arguments.

The larger of two numbers; `'m_ax r_/` is the largest item.

```
      3 m_ax 5
5
      'm_ax r_/ v
3
```

### `m_in`

`Num a => a -> a -> a`, two arguments.

The smaller of two numbers.

```
      3 m_in 5
3
      2 m_in v
2 1 2
```

### `d_iv`

`Int -> Int -> Int`, two arguments.

Whole-number division, in maths order: `7 d_iv 2` is 3.

```
      7 d_iv 2
3
```

### `m_od`

`Int -> Int -> Int`, two arguments.

Remainder, in maths order: `7 m_od 3` is 1 (the left argument is
divided by the right).

```
      7 m_od 3
1
      (r_ange 6) m_od 2
1 0 1 0 1 0
```

### `n_eg`

`Num a => a -> a`, one argument.

Negate.

```
      n_eg v
-3 -1 -2
```

### `a_bs`

`Num a => a -> a`, one argument.

Absolute value.

```
      a_bs -3 4 -5
3 4 5
```

### `f_loor`

`Num a => a -> Int`, one argument.

Round down to an Int.

```
      f_loor 2.5 -2.5
2 -3
```

### `c_eiling`

`Num a => a -> Int`, one argument.

Round up to an Int.

```
      c_eiling 2.5 -2.5
3 -2
```

### `r_ound`

`Num a => a -> Int`, one argument.

Round to the nearest Int; a number exactly halfway between two goes to
the even one (IEEE round-half-to-even), so rounding many halves does
not drift upward on average.

```
      r_ound 2.4 2.6 -2.6
2 3 -3
      r_ound 0.5 1.5 2.5 -2.5
0 2 2 -2
```

### `e_xp`

`Num a => a -> Float`, one argument.

e to a power.

```
      e_xp 1
2.718281828459045
```

### `l_og`

`Num a => a -> Float`, one argument.

Natural logarithm.

```
      l_og e_xp 2
2.0
```

### `f_loat`

`Num a => a -> Float`, one argument.

An Int as a Float. A Float prints in the shortest form that reads back
exactly, always with a `.`, so a whole Float shows `.0` and a sum
shows every digit it holds.

```
      f_loat 3
3.0
      1 / 3
0.3333333333333333
      0.1 + 0.2
0.30000000000000004
```

## Bits

Bitwise operations on the 64-bit two's-complement Int and on the Byte,
item by item with a single value extending as in arithmetic. They take
a class of their own, Bits, so a Float or a Char is a type error, and
both sides are Ints or both are Bytes (a shift's count is always an
Int); a comparison used as a number is an Int and takes part. On a
Byte they stay within 0 to 255. The logical `&`, `|` and
`n_ot` work on truth values; a logical xor is `!=`.

### `b_itAnd`

`Bits a => a -> a -> a`, two arguments.

The bits set in both.

```
      12 b_itAnd 10
8
```

### `b_itOr`

`Bits a => a -> a -> a`, two arguments.

The bits set in either.

```
      12 b_itOr 10
14
```

### `b_itXor`

`Bits a => a -> a -> a`, two arguments.

The bits set in one but not the other.

```
      12 b_itXor 10
6
      5 b_itXor 3 5 6
6 0 3
      (b_yte 12) b_itXor b_yte 10 255
0x06 0xf3
```

### `b_itNot`

`Bits a => a -> a`, one argument.

Every bit flipped: `-1 - x` on the two's-complement Int, `255 - x` on
a Byte.

```
      b_itNot 0 5 -1
-1 -6 0
      b_itNot b_yte 0 15
0xff 0xf0
```

### `s_hiftLeft`

`Bits a => Int -> a -> a`, two arguments.

`n s_hiftLeft x` is x shifted left n places (n from 0 to 64 on an Int,
0 to 8 on a Byte), doubling it n times; an error when a 1 bit, or the
sign, would be lost.

```
      3 s_hiftLeft 1 5
8 40
      63 s_hiftLeft 1
error[integer-overflow]: 1 shifted left 63 places does not fit an Int (s_hiftLeftWrap drops the bits)
      3 s_hiftLeft b_yte 1 31
0x08 0xf8
      1 s_hiftLeft b_yte 128
error[integer-overflow]: 0x80 shifted left 1 places does not fit a Byte (s_hiftLeftWrap drops the bits)
```

### `s_hiftLeftWrap`

`Bits a => Int -> a -> a`, two arguments.

`n s_hiftLeftWrap x` shifts left and drops the bits past the top on
purpose (hashes, random number generators).

```
      4 s_hiftLeftWrap 1152921504606846977
16
      1 s_hiftLeftWrap b_yte 129
0x02
```

### `s_hiftRight`

`Bits a => Int -> a -> a`, two arguments.

`n s_hiftRight x` shifts right n places. On an Int the sign is copied
in from the top, so a negative number stays negative; a Byte has no
sign, so zeros come in.

```
      2 s_hiftRight 20 21 -20
5 5 -5
      1 s_hiftRight b_yte 128 255
0x40 0x7f
```

## Bytes

A Byte holds 0 to 255. It is its own kind of item beside the numbers
and the characters: a Byte vector, matrix or array of any rank is an
ordinary array, and every structural built-in works on it, padding with
00. It prints as `0x` and two hex digits, so it never reads as an Int;
boxed, its frame carries the mark `x`. A Byte
compares with Bytes (`=`, `<`, `s_ort`, `i_ndexOf`) and takes the bit
operations, but it is not a number: there is no arithmetic on Bytes,
which therefore never overflow; compute in Int and convert. An array
never mixes Bytes with Ints or Characters. There is no Byte literal and
no conversion between Byte and Char: text and bytes meet only through
an encoding.

### `b_yte`

`Int -> Byte`, one argument.

`b_yte n` is the Int n as a Byte, item by item; an error outside 0 to
255, never truncated.

```
      b_yte 0 1 72 255
0x00 0x01 0x48 0xff
      2 3 r_eshape b_yte 0 15 16 127 128 255
0x00 0x0f 0x10
0x7f 0x80 0xff
      b_yte 256
error[domain]: b_yte takes 0 to 255, not 256 (b_yteWrap wraps on purpose)
```

### `b_yteWrap`

`Int -> Byte`, one argument.

`b_yteWrap n` is `n m_od 256` as a Byte: it wraps on purpose, the name
saying so (hashes, checksums).

```
      b_yteWrap 256 -1 513 1000
0x00 0xff 0x01 0xe8
```

### `i_nt`

`Byte -> Int`, one argument.

`i_nt b` is the Byte b as an Int, from 0 to 255; it never fails.

```
      i_nt b_yte 0 72 255
0 72 255
      'b_itXor r_/ i_nt b_yte 1 2 4
7
```

## Trigonometry

Angles are in radians. Each gives a Float, item by item, for any
number.

### `s_in`

`Num a => a -> Float`, one argument.

Sine.

```
      s_in 0 1
0.0 0.8414709848078965
```

### `c_os`

`Num a => a -> Float`, one argument.

Cosine.

```
      c_os p_i @
-1.0
```

### `a_tan`

`Num a => a -> Float`, one argument.

Arctangent, the angle whose tangent is the argument.

```
      4 * a_tan 1
3.141592653589793
```

### `p_i`

`Unit -> Float`, one argument.

The constant pi. It is niladic, so it is applied to `@`.

```
      p_i @
3.141592653589793
```

### `t_anh`

`Num a => a -> Float`, one argument.

The hyperbolic tangent: exact near 0 (no cancellation) and 1.0 for a
large argument (no overflow), as libm gives it.

```
      t_anh 0.5 1e-10 1000
0.46211715726000974 0.0000000001 1.0
```

### `s_qrt`

`Num a => a -> Float`, one argument.

The square root, correctly rounded (`^ 0.5` is not); a negative
argument is `error[domain]`.

```
      s_qrt 2 16
1.4142135623730951 4.0
```

### `e_xpm1`

`Num a => a -> Float`, one argument.

`e_xp x - 1`, exact for an `x` near 0, where the subtraction loses
every digit.

```
      e_xpm1 1e-10
0.000000000100000000005
```

### `l_og1p`

`Num a => a -> Float`, one argument.

`l_og 1 + x`, exact for an `x` near 0; the argument must be above -1.

```
      l_og1p 1e-10
0.00000000009999999999500001
```

### `e_rf`

`Num a => a -> Float`, one argument.

The Gauss error function: the normal distribution's CDF is
`0.5 * 1 + e_rf x / s_qrt 2`.

```
      e_rf 0 0.5 3
0.0 0.5204998778130465 0.9999779095030014
      0.5 * 1 + e_rf 1 / s_qrt 2
0.8413447460685429
```

### `e_rfc`

`Num a => a -> Float`, one argument.

The complementary error function, `1 - e_rf x`, exact in the tail
where that subtraction gives 0.

```
      e_rfc 0.5 3
0.4795001221869535 0.000022090496998585438
      2 * p_i @
6.283185307179586
```

## Comparisons and logic

Comparisons give 1 for true and 0 for false, item by item. Everything
reads right to left with no precedence, so the left side of `&` or
`|` needs parentheses when it is itself an expression.

### `=`

`(Eq a, Truthy b) => a -> a -> b`, two arguments.

Equal (any scalar type).

```
      3 = 3
1
      v = 1
0 1 0
```

### `!=`

`(Eq a, Truthy b) => a -> a -> b`, two arguments.

Not equal.

```
      v != 1
1 0 1
```

### `<`

`(Ord a, Truthy b) => a -> a -> b`, two arguments.

Less than (numbers and characters).

```
      v < 2
0 1 0
```

### `>`

`(Ord a, Truthy b) => a -> a -> b`, two arguments.

Greater than.

```
      v > 2
1 0 0
```

### `<=`

`(Ord a, Truthy b) => a -> a -> b`, two arguments.

At most.

```
      v <= 2
0 1 1
```

### `>=`

`(Ord a, Truthy b) => a -> a -> b`, two arguments.

At least.

```
      v >= 2
1 0 1
```

### `e_q~`

`(Num a, Truthy b) => a -> a -> b`, two arguments.

Equal within a small tolerance, for Floats.

```
      (0.1 + 0.2) e_q~ 0.3
1
```

### `&`

`(Truthy a, Truthy b) => a -> a -> b`, two arguments.

And.

```
      1 1 0 & 1 0 0
1 0 0
```

### `|`

`(Truthy a, Truthy b) => a -> a -> b`, two arguments.

Or.

```
      1 1 0 | 1 0 0
1 1 0
```

### `n_ot`

`(Truthy a, Truthy b) => a -> b`, one argument.

Not.

```
      n_ot 1 0
0 1
```

## Structure

The structural functions work along the first axis unless given
another: a subscript after the name picks the axis (`t_ake_2`), by
moving it to the front, applying the function and moving it back.
In the examples, `M` is `2 3 r_eshape r_ange 6`, two rows 1 2 3 and
4 5 6: axis 1 has length 2, axis 2 length 3.

### `s_hape`

`a -> Int`, one argument.

The length of each axis.

```
      s_hape v
3
      s_hape M
2 3
```

### `t_ally`

`a -> Int`, one argument.

How many items along the first axis: the rows of a matrix. With a
subscript it counts along that axis only when the result keeps a rank
the rule allows: `t_ally_2` would drop two ranks, an error. Of a string it
counts characters, which are Unicode code points, not bytes and not
always glyphs: an accent written as a separate combining mark counts
as one more (docs/xetal-strings.md).

```
      t_ally v
3
      t_ally M
2
      t_ally "a\\b"
3
      t_ally_1 M
2
      t_ally_2 M
error[axis]: a function under an axis subscript changed the rank from 2 to 0
```

### `r_ankOf`

`a -> Int`, one argument.

The number of axes, `t_ally s_hape v`: 0 for a scalar (a box too), 1
for a vector, 2 for a matrix.

```
      r_ankOf 7
0
      r_ankOf v
1
      r_ankOf M
2
```

### `r_ange`

`Int -> Int`, one argument.

The numbers 1 to n.

```
      r_ange 5
1 2 3 4 5
```

### `o_ffsets`

`Int -> Int`, one argument.

The numbers 0 to n - 1.

```
      o_ffsets 5
0 1 2 3 4
```

### `r_eshape`

`Int -> a -> a`, two arguments.

The items of the right argument, taken in order and repeated as
needed, into the shape on the left.

```
      2 3 r_eshape r_ange 6
1 2 3
4 5 6
      2 2 r_eshape 7
7 7
7 7
```

### `r_avel`

`a -> a`, one argument.

Every item as one vector, row after row. With axis 2, column after
column.

```
      r_avel M
1 2 3 4 5 6
      r_avel_2 M
1 4 2 5 3 6
```

### `f_irst`

`a -> a`, one argument.

The first item along the first axis: the first row. With a subscript,
along that axis: `f_irst_2` is the first column.

```
      f_irst v
3
      f_irst M
1 2 3
      f_irst_1 M
1 2 3
      f_irst_2 M
1 4
```

### `t_ake`

`Int -> a -> a`, two arguments.

The first n items (the last n for a negative n) along the first axis,
or along the subscript's axis. Taking more than there are pads with 0 or
a space (APL's overtake; `t_akeExact` fails instead); an empty text pads
with spaces, while an empty array of numbers is `error[empty]` (it does
not record Int, Float or Bool).

```
      5 t_ake "ab"
ab   
      2 t_ake v
3 1
      -2 t_ake v
1 2
      1 t_ake M
1 2 3
      1 t_ake_1 M
1 2 3
      1 t_ake_2 M
1
4
      "[" c_at (3 t_ake "") c_at "]"
[   ]
```

### `d_rop`

`Int -> a -> a`, two arguments.

All but the first n items (the last n for a negative n), along the
first axis or the subscript's. Dropping more than there are gives an
empty array (`d_ropExact` fails instead).

```
      1 d_rop v
1 2
      1 d_rop M
4 5 6
      1 d_rop_1 M
4 5 6
      1 d_rop_2 M
2 3
5 6
```

### `s_elect`

`Int -> a -> a`, two arguments.

The items at the given positions (from 1) along the first axis, or
along the subscript's axis. This is how to index: a position outside
the array is an error, never a wrong or padded item (`i_nBounds?`
tests positions first).

```
      3 1 s_elect v
2 3
      2 s_elect M
4 5 6
      2 s_elect_1 M
4 5 6
      2 s_elect_2 M
2 5
      4 s_elect v
error[index]: index 4 is outside 1..3
```

### `t_akeExact`

`Int -> a -> a`, two arguments.

Like `t_ake`, but a count larger than the array (from either end) is
`error[index]`, never padding: the cut to use when the items must be
there.

```
      2 t_akeExact v
3 1
      -2 t_akeExact v
1 2
      1 t_akeExact_2 M
1
4
      4 t_akeExact v
error[index]: 4 t_akeExact: the array has 3 major cells, not 4
```

### `d_ropExact`

`Int -> a -> a`, two arguments.

Like `d_rop`, but a count larger than the array (from either end) is
`error[index]`, never an empty result.

```
      1 d_ropExact v
1 2
      3 d_ropExact v

      4 d_ropExact v
error[index]: 4 d_ropExact: the array has 3 major cells, not 4
```

### `i_nBounds?`

`Truthy b => Int -> a -> b`, two arguments.

Whether each position on the left is one `s_elect` would find in the
leading axis of the right (from 1 to its length): the test for an
index that comes from data. For another axis, compare with its extent
(`i <= 2 s_elect s_hape M`).

```
      0 1 3 4 i_nBounds? v
0 1 1 0
      3 i_nBounds? M
0
      (w_here 2 5 i_nBounds? v) s_elect 2 5
2
```

### `a_mend`

`a -> (Int, a) -> a`, two arguments.

Amend: a new array with the items at the given positions (from 1)
replaced, the array itself unchanged. The positions and the values
come as a tuple: one value for each position, or one value for them
all; a position given twice takes its last value. With a subscript
the positions go along that axis, each value a cell along it. A
position outside the array is an error.

```
      v a_mend (1 3, 0 9)
0 1 9
      v a_mend (1 3, 0)
0 1 0
      M a_mend (2, 0 0 0)
1 2 3
0 0 0
      M a_mend_2 (3, 0 0)
1 2 0
4 5 0
```

### `r_eplicate`

`Truthy a => a -> b -> b`, two arguments.

Replicate: each item (each row of a matrix) repeated as many times as
its count on the left, so a 0 drops it and a mask of 1s and 0s keeps
the items where it is 1; one count extends to every item, and with a
subscript the counts go along that axis. A negative count is an error.

```
      1 0 2 r_eplicate "abc"
acc
      (v > 1) r_eplicate v
3 2
      2 r_eplicate v
3 3 1 1 2 2
      0 2 r_eplicate M
4 5 6
4 5 6
      1 0 2 r_eplicate_2 M
1 3 3
4 6 6
      1 -1 2 r_eplicate v
error[domain]: a count cannot be -1
```

### `e_ncode`

`Int -> Int -> Int`, two arguments.

Encode: the digits of a number in the radix on the left, most
significant first (APL's encode). Radixes may differ from digit to
digit (hours, minutes, seconds), a radix of 0 takes all that is left,
and digits beyond the radix are dropped. A vector gives one column of
digits per item. A negative number takes floored remainders, as in
APL: each digit is 0 or more and below its radix, so in base 2 the
digits are its two's complement, and a leading 0 radix keeps the sign.

```
      2 2 2 2 e_ncode 11
1 0 1 1
      24 60 60 e_ncode 3725
1 2 5
      0 10 e_ncode 123
12 3
      2 2 2 e_ncode 0 1 2 3
0 0 0 0
0 0 1 1
0 1 0 1
      2 2 2 e_ncode -1
1 1 1
      0 10 e_ncode -123
-13 7
      2 2 e_ncode M
error[rank]: e_ncode needs a scalar or a vector, got shape 2 3
```

### `d_ecode`

`Num a => a -> a -> a`, two arguments.

Decode: the number whose digits, in the radix on the left, are on the
right (APL's decode), the inverse of `e_ncode`. One radix extends to
every digit; a matrix gives one number per column. It is Horner's rule
on any numbers, radix and digits of one type, so on Floats `x d_ecode
r_ev c` is the polynomial with coefficients c (lowest first) at x.

```
      2 d_ecode 1 0 1 1
11
      10 d_ecode 1 2 3
123
      24 60 60 d_ecode 1 2 5
3725
      2 d_ecode 2 2 2 e_ncode 0 1 2 3
0 1 2 3
      2.0 d_ecode 3.0 -2.0 1.0
9.0
      0.5 d_ecode r_ev 1.0 -2.0 3.0
0.75
      2 2 d_ecode 1 0 1
error[length-mismatch]: 2 radix values for 3 digits
```

### `e_nclose`

`Any a => a -> Box a`, one argument.

Enclose: the whole value as one item, a box, so arrays can be items of
other arrays; a strand of strings encloses each string. A nested array
prints in frames, as APL2's DISPLAY draws them (shown here as `xetal
--ascii` draws them; a terminal gets box characters): an arrow along
the top, a down arrow for each leading axis, and a mark at the bottom
for what it holds (`~` numbers, `e` boxes).
A tuple is no array item, but it can be boxed: `e_nclose (1, 2.5)` is
a box of type `Box (Int, Float)`.

```
      e_nclose "abc"
.-------.
| .>--. |
| |abc| |
| '---' |
'e------'
      "ab" "cde"
.>-----------.
| .>-. .>--. |
| |ab| |cde| |
| '--' '---' |
'e-----------'
      (e_nclose v) c_at e_nclose 1 2
.>--------------.
| .>----. .>--. |
| |3 1 2| |1 2| |
| '~----' '~--' |
'e--------------'
      t_ally "ab" "cde"
2
      e_nclose (1, 2.5)
.--------.
|(1, 2.5)|
'e-------'
```

### `d_isclose`

`Any a => Box a -> a`, one argument.

Disclose: what a box holds. It opens one box (select one item first).

```
      d_isclose e_nclose "abc"
abc
      d_isclose 2 s_elect "ab" "cde"
cde
      d_isclose "ab" "cde"
error[rank]: d_isclose opens one box, got shape 2
      d_isclose e_nclose (1, 2.5)
(1, 2.5)
```

### `g_lyphs`

`Char -> Box Char`, one argument.

Glyphs: a text split into what a reader sees as one character each,
Unicode's extended grapheme clusters (UAX 29), one box per glyph. A
letter with a separate accent, an emoji with a skin tone, a joined emoji
or a flag is one glyph of several code points, so `t_ally g_lyphs t`
counts what a person sees while `t_ally t` counts code points; every
array function then works by glyph, and `e_nlist` joins the glyphs back
(docs/xetal-strings.md).

```
      g_lyphs "ab"
.>--------.
| .>. .>. |
| |a| |b| |
| '-' '-' |
'e--------'
      t_ally g_lyphs "hello"
5
      e_nlist r_ev g_lyphs "abc"
cba
```

### `m_ix`

`Any a => Box a -> a`, one argument.

Mix: an array of boxes as one array, the boxes' axes first and the
items' after. An item of lower rank gets leading axes of length 1, and
a shorter one is padded at the end with its kind's fill (0 for
numbers, a space for characters), so ragged results of `m_ap` become a
matrix.

```
      m_ix '{ r_ange _r } m_ap v
1 2 3
1 0 0
1 2 0
      m_ix "ab" "cde"
ab 
cde
```

### `e_nlist`

`Any a => Box a -> a`, one argument.

Enlist: the items of every box, raveled and joined into one vector (a
raze); one level of boxing goes, so a box of boxes enlists in two calls.
The boxes' kind is kept even when they are all empty; no boxes at all
gives an empty number vector, as `m_ix` does.

```
      e_nlist '{ r_ange _r } m_ap 1 2 3
1 1 2 1 2 3
      e_nlist "ab" "" "cde"
abcde
```

### `d_isplay`

`a -> Char`, one argument.

Display: any value as APL2's DISPLAY draws it, as a character matrix,
flat arrays framed too: an arrow along the top, a down arrow for each
leading axis, and a mark at the bottom for what it holds (`~` numbers,
a plain line characters, `e` boxes); a simple scalar is itself. `xetal
--box` prints every array result this way (shown here as `xetal
--ascii` draws them).

```
      d_isplay M
.>----.
v1 2 3|
|4 5 6|
'~----'
      d_isplay "abc"
.>--.
|abc|
'---'
      d_isplay "ab" "cde"
.>-----------.
| .>-. .>--. |
| |ab| |cde| |
| '--' '---' |
'e-----------'
      s_hape d_isplay v
3 7
      d_isplay 5
5
```

### `p_artition`

`Truthy a => a -> b -> Box b`, two arguments.

Partition: the items (rows of a matrix) cut into pieces by the keys on
the left, one per item: a new piece starts where the key goes up, and
an item with key 0 is left out, so a mask of 1s and 0s cuts out the
runs of 1s. Each piece is a box; one key extends to every item.

```
      t_ally (1 1 0 1 1 1 0 1) p_artition "ab cde f"
3
      d_isclose 2 s_elect (1 1 0 1 1 1 0 1) p_artition "ab cde f"
cde
      '[t_ally d_isclose] e_ach ("a bb  ccc" != f_irst " ") p_artition "a bb  ccc"
1 2 3
      1 1 p_artition 1 2 3
error[length-mismatch]: 2 keys for 3 cells
```

### `c_at`

`a -> a -> a`, two arguments.

Join along the first axis, or with a subscript along that axis of both
arguments: `c_at_2` puts matrices side by side. The other axes must
match; a single value extends, and an argument of one rank less is one
row (or, along axis 2, one column).

```
      1 2 c_at 3 4
1 2 3 4
      M c_at M
1 2 3
4 5 6
1 2 3
4 5 6
      M c_at_2 M
1 2 3 1 2 3
4 5 6 4 5 6
      M c_at_2 0 9
1 2 3 0
4 5 6 9
      M c_at_2 1 2 3
error[shape-mismatch]: shapes differ: 2 3 and 3
```

### `r_equireShape`

`Int -> a -> a`, two arguments.

A shape check: the value on the right, unchanged, when its shape is the
extents on the left, and an error naming both shapes otherwise. A
macro can emit it after a step whose shape it promises, and `xetal
lint` reads it as a fact: from there on the value has that shape, so a
later mismatch is found before the program runs (`shape-mismatch`).

```
      2 3 r_equireShape M
1 2 3
4 5 6
      3 r_equireShape v
3 1 2
      3 2 r_equireShape M
error[shape-mismatch]: shape 2 3, expected 3 2
```

## Reduce, scan, each and table

These take a function as an operand, written quoted before them
(`'+ r_/`): the nearest quoted function is their first argument.

### `r_/`

`(a -> a -> a) -> a -> a`, two arguments.

Reduce: combine the items along the first axis with the function, from
the right (`'- r_/ 1 2 3` is 1 - (2 - 3)). On a matrix that combines
the rows. A subscript picks the axis; two digits reduce both axes.

```
      '+ r_/ v
6
      '- r_/ 1 2 3
2
      '+ r_/ M
5 7 9
      '+ r_/_1 M
5 7 9
      '+ r_/_2 M
6 15
      '+ r_/_12 M
21
      'm_ax r_/_2 M
3 6
```

### `s_\`

`(a -> a -> a) -> a -> a`, two arguments.

Scan: every running reduce, the last being the whole reduce. On a
matrix down the rows; with a subscript along that axis.

```
      '+ s_\ v
3 4 6
      '+ s_\ M
1 2 3
5 7 9
      '+ s_\_1 M
1 2 3
5 7 9
      '+ s_\_2 M
1 3  6
4 9 15
```

### `e_ach`

`(a -> b) -> a -> b`, two arguments.

Apply a function to every item. Given a dyadic function it pairs items
of two arrays.

```
      'n_eg e_ach v
-3 -1 -2
      '{ _r * 10 } e_ach v
30 10 20
      1 2 3 '+ e_ach 10 20 30
11 22 33
```

### `m_ap`

`Any b => (a -> b) -> a -> Box b`, two arguments.

Map: the function on each item, every result boxed, so the function may
give an array (e_ach wants one value per item).
A function giving a tuple makes a vector of boxed tuples, the array of
tuples (e_ach cannot hold them).

```
      t_ally 'r_ange m_ap 1 2 3
3
      d_isclose 3 s_elect 'r_ange m_ap 1 2 3
1 2 3
      '[t_ally d_isclose] e_ach 'r_ange m_ap 1 2 3
1 2 3
      '{ k -> (k, f_loat k) } m_ap 1 2
.>----------------------.
| .--------. .--------. |
| |(1, 1.0)| |(2, 2.0)| |
| 'e-------' 'e-------' |
'e----------------------'
      '{ k -> (k, k) } e_ach 1 2
error[type-mismatch]: expected an array, found a tuple
```

### `t_able`

`(a -> b -> c) -> a -> b -> c`, three arguments.

Every pairing of an item on the left with one on the right (APL's
outer product): the result has both shapes.

```
      1 2 3 '* t_able 1 2 3
1 2 3
2 4 6
3 6 9
```

### `i_nner`

`(a -> b -> c) -> (c -> c -> c) -> a -> b -> c`, four arguments.

Inner product: `A '+ '* i_nner B` is matrix multiplication (the last
axis of A with the first of B).

```
      (2 2 r_eshape 1 2 3 4) '+ '* i_nner 2 2 r_eshape 1 2 3 4
 7 10
15 22
```

### `c_ompose`

`(Any a, Any b, Any c) => (a -> b) -> (b -> c) -> a -> c`, three arguments.

`'f 'g c_ompose x` is f applied to g applied to x; the atop train
`[f g] x` is the same.

```
      'n_eg 'a_bs c_ompose -5
-5
      [n_eg a_bs] -5
-5
```

### `t_hen`

`(Any a, Any b, Any c) => (a -> b) -> (c -> a) -> c -> b`, three arguments.

`'f 'g t_hen x` is g applied to f applied to x: composition in
pipeline order, f then g, as Haskell's `>>>` and F#'s `>>`. It
applies the function written first first; `c_ompose` applies the one
nearest its name first. Given one operand, `'g t_hen` is "then g".

```
      'n_eg 'a_bs t_hen -5
5
      'n_eg 'a_bs c_ompose -5
-5
      '{ _r * 10 } '{ _r + 1 } t_hen 2
21
```

### `s_wap`

`(Any a, Any b, Any c) => (a -> b -> c) -> b -> a -> c`, three arguments.

`x 'f s_wap y` is `y f x`: the arguments swapped.

```
      10 '- s_wap 3
-7
```

### `p_ower`

`Any a => (a -> a) -> Int -> a -> a`, three arguments.

`n 'f p_ower x` applies f to x n times; `f_^n` is the same with a
literal count.
The value may be a tuple, a state of several arrays that each step
takes apart with a pattern.

```
      3 'n_eg p_ower 5
-5
      n_eg^3 5
-5
      3 '{ (w, k) -> (w * 0.5, k + 1) } p_ower (8.0 4.0, 0)
(1.0 0.5, 3)
```

### `n_wise`

`Any a => (a -> a -> a) -> Int -> a -> a`, three arguments.

N-wise reduction: `n 'f n_wise v` reduces f over every window of n
consecutive items (rows of a matrix), as `r_/` reduces, so `2 '-` gives
the differences of neighbors and `3 '+` moving sums. A negative n
reverses each window first; a window of n is longer than the items by
at most one (n of one more gives none, 0 the identity once more than
there are items).

```
      2 '- n_wise 1 4 9 16
-3 -5 -7
      -2 '- n_wise 1 4 9 16
3 5 7
      3 '+ n_wise v c_at v
6 6 6 6
      2 'c_at n_wise "abc"
ab
bc
```

### `r_ank`

`(Any a, Any b) => (a -> b) -> Int -> a -> b`, three arguments.

The rank form: `k 'f r_ank x` applies f to each rank-k cell of x (the
cells made of its last k axes, so 1 means each row of a matrix and 0
each item) and puts the results back along x's other axes, padded as
`m_ix` pads them when they differ in length. A negative k counts the
leading axes instead: -1 is each major cell. A reduce along the last
axis, whatever the rank, is the rank form with k 1. With no cells, f
runs once on a cell of fill items (zeros, spaces) to learn the shape of
its results, so an empty result keeps the cells' axes.

```
      1 'g_rade r_ank N
2 3 1
2 3 1
      1 'r_ev r_ank M
3 2 1
6 5 4
      1 '{ '+ r_/ _r } r_ank M
6 15
      1 '{ '+ r_/ _r } r_ank v
6
      -1 '{ '+ r_/ _r } r_ank M
6 15
      s_hape 1 'r_ev r_ank 0 2 r_eshape 1
0 2
```

## Search and order

These work on the items along the first axis (the rows of a matrix).

### `i_ndexOf`

`Eq a => a -> a -> Int`, two arguments.

Where each item of the right argument is first found among the items
of the left, from 1; one past the end when it is not there.

```
      5 6 7 i_ndexOf 7 9
3 4
      M i_ndexOf 4 5 6
2
```

### `m_ember?`

`(Eq a, Truthy b) => a -> a -> b`, two arguments.

Whether each item of the left is among the items of the right.

```
      2 9 m_ember? 1 2 3
1 0
```

### `m_atch`

`(Match a, Truthy b) => a -> a -> b`, two arguments.

Whether both sides have the same shape and equal items (APL's match):
one result for the whole arrays, where `=` compares item by item. The
same items in another shape do not match.
Tuples match part by part, each part as a whole array (`=` does not
reach into a tuple).

```
      1 2 3 m_atch 1 2 3
1
      1 2 3 m_atch 1 2 4
0
      M m_atch M
1
      M m_atch 1 2 3 4 5 6
0
      1 m_atch 1 s_elect 1 2 3
1
      (1 2, 3.5) m_atch (1 2, 3.5)
1
      (1 2, 3.5) m_atch (2 1 r_eshape 1 2, 3.5)
0
      (1, 2) = (1, 2)
error[type-mismatch]: expected an array, found a tuple
```

### `u_nique`

`Eq a => a -> a`, one argument.

The items without repeats, in first-seen order.

```
      u_nique 3 1 3 2 1
3 1 2
```

### `w_ithout`

`Eq a => a -> a -> a`, two arguments.

The items of x that are not among the items of y, in x's order,
duplicates kept (the rows of a matrix x not among y's rows, y read as
`i_ndexOf` reads it).

```
      1 2 3 2 4 w_ithout 2 4
1 3
      "mississippi" w_ithout "s"
miiippi
      N w_ithout 6 4 5
3 1 2
```

### `s_ort`

`Ord a => a -> a`, one argument.

The items in ascending order (the rows of a matrix, compared in
order); with a subscript, sorted along that axis.

```
      s_ort 3 1 2
1 2 3
      s_ort N
3 1 2
6 4 5
      s_ort_2 N
1 2 3
4 5 6
```

### `g_rade`

`Ord a => a -> Int`, one argument.

The positions that would sort the items: `(g_rade v) s_elect v` is
`s_ort v`.

```
      g_rade 3 1 2
2 3 1
      g_rade_2 N
2 3 1
```

### `w_here`

`Truthy a => a -> Int`, one argument.

The positions of the 1s in a vector.

```
      w_here 0 1 1 0
2 3
      w_here_2 M
error[rank]: w_here needs a vector (nested arrays come later), got shape 3 2
```

## Rotate and reverse

### `o_-`

`Int -> a -> a`, two arguments.

Rotate: shift the items round by n (APL's rotate); positive n moves
items toward the front. Along the first axis by default, so a matrix's
rows move; with a subscript along that axis. A list of amounts gives
one result per amount.

```
      1 o_- v
1 2 3
      -1 o_- v
2 3 1
      1 o_- M
4 5 6
1 2 3
      1 o_-_1 M
4 5 6
1 2 3
      1 o_-_2 M
2 3 1
5 6 4
      -1 0 1 o_- v
2 3 1
3 1 2
1 2 3
```

### `r_ev`

`a -> a`, one argument.

Reverse the order of the items along the first axis (the rows of a
matrix), or along the subscript's axis.

```
      r_ev v
2 1 3
      r_ev M
4 5 6
1 2 3
      r_ev_1 M
4 5 6
1 2 3
      r_ev_2 M
3 2 1
6 5 4
```

### `o_\`

`a -> a`, one argument.

Transpose: reverse the order of the axes, so a matrix's rows become
its columns; a vector or a single value is unchanged. A subscript of
two axes swaps just those two.

```
      o_\ M
1 4
2 5
3 6
      s_hape o_\ 2 3 4 r_eshape 0
4 3 2
      s_hape o_\_23 2 3 4 r_eshape 0
2 4 3
      o_\_2 M
error[axis]: o_\ swaps two axes: write o_\_jk, got 1 axis
```

### `t_ranspose`

`Int -> a -> a`, two arguments.

Permute the axes: the left argument lists each axis once, and axis i
of the right argument becomes the axis that item i of the list names
(APL's dyadic transpose), so `3 1 2` moves axis 1 to the end. Listing
the axes in reverse is `o_\`.

```
      2 1 t_ranspose M
1 4
2 5
3 6
      s_hape 3 1 2 t_ranspose 2 3 4 r_eshape 0
3 4 2
      1 1 t_ranspose M
error[domain]: a permutation lists each axis once, got 1 1
```

## System values, character codes and the clock

### `[]A`

`Char`, a system value, no arguments.

The alphabet, the uppercase letters: a system value, written without
an underline and read where it is used.

```
      []A
ABCDEFGHIJKLMNOPQRSTUVWXYZ
      3 t_ake []A
ABC
```

### `[]D`

`Char`, a system value, no arguments.

The digits, as characters.

```
      []D
0123456789
```

### `[]AV`

`Char`, a system value, no arguments.

The atomic vector: every character, ASCII 0 to 127 (source is ASCII),
so a character's code is its place in it, less one.

```
      t_ally []AV
128
      66 s_elect []AV
A
```

### `[]IO`

`Int`, a system value, no arguments.

The index origin: always 1 (there is no setting).

```
      []IO
1
```

### `[]U_CS`

`Char -> Int`, one argument.

The code of each character, keeping the shape. Codes go back to
characters with `[]U_CHAR`.

```
      []U_CS "Hi"
72 105
      ([]U_CS "a") - []U_CS "A"
32
```

### `[]U_CHAR`

`Int -> Char`, one argument.

The character of each code: any Unicode scalar value, 0 to 1114111
without the surrogates (55296 to 57343); another code is an error. It
reads `[]U_CS` backward, so codes round-trip, and Latin-1 bytes decode
by it alone (each byte is the code point of the same number).

```
      []U_CHAR 72 105
Hi
      []U_CHAR 1 + []U_CS "HAL"
IBM
      []U_CS []U_CHAR 233 128512
233 128512
      []U_CHAR 55296
error[domain]: []U_CHAR takes Unicode scalar values (0 to 1114111, no surrogates), got 55296
```

### `[]TS`

`Int`, a system value, no arguments.

The local time stamp: year, month, day, hour, minute, second and
millisecond, read each time it is used (a host without a clock reports
`error[no-clock]`). Shown here by its shape, since it changes.

```
      s_hape []TS
7
      2026 <= 1 s_elect []TS
1
```

### `[]D_L`

`Num a => a -> Float`, one argument.

Wait the given seconds (an Int or a Float); the result is the seconds
actually waited, at least those asked for. A negative delay is an
error.

```
      ([]D_L 0.01) >= 0.01
1
      []D_L -1
error[domain]: a delay is a finite number of seconds, 0 or more, not -1
```

### `[]ARGS`

`Box Char`, a system value, no arguments.

The program's arguments: the words given after its file, in
order and as given, each a boxed text. Every word after the file is
the program's, flags and `--` included, so `xetal run prog.xtl -n 5`
and a `#!/usr/bin/env xetal` script run as `./prog.xtl -n 5` both give
`-n` and `5`; xetal's own options go before the file. Without a file
(`-e`, the REPL, the live demo) it is empty, never an error.

```
      t_ally []ARGS
0
      "-v" "-n" "5" i_ndexOf e_nclose "-n"
2
```

### `[]ENV`

`Box Char`, a system value, no arguments.

The environment: a matrix of boxed texts with a row for each
environment variable, in name order, and two columns, its name and its
value. It is read each time it is used. A variable whose name or value
is not UTF-8 is left out, and where there is no environment (the live
demo) it has no rows, never an error. One variable's value, by its
name: with `env := []ENV` and `names := 1 s_elect_2 env`, the row is
`names i_ndexOf e_nclose "HOME"` and the value
`d_isclose 2 s_elect row s_elect env`; a name that is not set gives a
row one past the last.

```
      1 d_rop s_hape []ENV
2
```

### `[]R_UN`

`Input a => a -> Box Char -> (Int, Char, Char)`, two arguments.

Run a command: a list of boxed texts, the program and then each
argument, given to the program as written (no shell, so nothing is
split or expanded). The left argument is its standard input: `@` for
none, or a text. The result is a tuple of three parts: the exit
status, what the command wrote to standard output and what it wrote to
standard error. A status that is not 0 is a value; a command that
cannot be started is an error, which a trap catches. Two runs make a
pipeline, the first one's output given as the second one's input. It
waits for the command to end. A command does not run in the live demo,
and in a macro's body only when whoever runs xetal sets
XETAL_MACRO_RUN=1.

```
      @ []R_UN "echo" "hello"
(0, "hello\n", "")
      "to the command" []R_UN e_nclose "cat"
(0, "to the command", "")
```

## Effects, identity, text and files

### `p_rint!`

`Any a => a -> a`, one argument.

Print a value and give it back (the ! marks an effect).

```
      p_rint! v
3 1 2
3 1 2
```

### `r_oll!`

`Int -> Int`, one argument.

A random whole number from 1 to n for every n (seeded here, so the
example repeats).

```
      r_oll! 6 6 6
6 2 1
```

### `i_d`

`Any a => a -> a`, one argument.

The value itself. As the left function of a fork it gives the
argument unchanged: `[i_d F G] x` is `(i_d x) F (G x)`, that is
`x F (G x)` (a hook); `[i_d - n_eg] 5` is `5 - (n_eg 5)`.

```
      i_d v
3 1 2
      [i_d - n_eg] 5
10
```

### `l_eft`

`(Any a, Any b) => a -> b -> a`, two arguments.

The left argument. In a dyadic train, `x [l_eft F r_ight] y` is
`x F y`, so the tacks pick an argument for each side of a fork.

```
      1 l_eft 2
1
      3 [l_eft - r_ight] 4
-1
```

### `r_ight`

`(Any a, Any b) => a -> b -> b`, two arguments.

The right argument.

```
      1 r_ight 2
2
      1 2 [r_ight c_at l_eft] 3
3 1 2
```

### `f_ormat`

`a -> Char`, one argument.

A value as the text it prints as.

```
      f_ormat 3.5
3.5
      t_ally f_ormat 1 2 3
5
```

### `n_umbers`

`Char -> Float`, one argument.

The numbers in a text, as Floats.

```
      n_umbers "1 2.5 -3"
1.0 2.5 -3.0
```

### `[]N_PUT`

`Char -> Char -> Int`, two arguments.

Write the text on the left to the file on the right as UTF-8 (made,
with its directories, if missing); how many characters it wrote.

```
      "hello" []N_PUT "work/reference.txt"
5
```

### `[]N_GET`

`Char -> Char`, one argument.

A file's text, read as UTF-8: a byte-order mark at its start is dropped,
line endings are kept as they are (`\r\n` is two characters), and a
file that is not valid UTF-8 is an error, `bad-text`, naming the byte.

```
      []N_GET "work/reference.txt"
hello
```

### `[]N_PUTE`

`Char -> (Char, Char) -> Int`, two arguments.

`[]N_PUT` in a named encoding: the text on the left written to the file
and encoding on the right, `utf-8` or `latin-1` (Latin-1 is one byte a
character, the code point's number). A character the encoding cannot
hold is an error, `unencodable`, and nothing is written; another
encoding name is `bad-encoding`.

```
      ("caf" c_at []U_CHAR 233) []N_PUTE ("work/reference-latin1.txt", "latin-1")
4
```

### `[]N_GETE`

`(Char, Char) -> Char`, one argument.

`[]N_GET` in a named encoding: the text of the file in the encoding the
tuple names, `utf-8` or `latin-1`.

```
      []N_GETE ("work/reference-latin1.txt", "latin-1")
café
```

### `[]B_PUT`

`Byte -> Char -> Int`, two arguments.

`bytes []B_PUT path` writes a Byte array, in row order, as the file's
bytes (the file and its directories made if missing, replaced if
there), never encoding anything; it gives how many bytes it wrote.

```
      (b_yte 0 1 127 128 200 255) []B_PUT "work/reference-bytes.bin"
6
```

### `[]B_GET`

`Char -> Byte`, one argument.

The bytes of a file, all of them, as a Byte vector: any file, text or
not, since nothing is decoded.

```
      []B_GET "work/reference-bytes.bin"
0x00 0x01 0x7f 0x80 0xc8 0xff
```

### `[]B_GETR`

`(Char, Int, Int) -> Byte`, one argument.

`[]B_GETR (path, offset, length)` reads `length` bytes from `offset`,
counted from 0, without reading the rest of the file (a header, a span
of a large file). A range that goes past the end is an error,
`past-end`, naming the file's length; a negative offset or length is a
`domain` error.

```
      []B_GETR ("work/reference-bytes.bin", 2, 3)
0x7f 0x80 0xc8
      i_nt []B_GETR ("work/reference-bytes.bin", 4, 2)
200 255
      []B_GETR ("work/reference-bytes.bin", 4, 8)
error[past-end]: []B_GETR: 8 bytes from 4 go past the end of work/reference-bytes.bin, which has 6
```

### `[]B_SIZE`

`Char -> Int`, one argument.

The length of a file in bytes, to plan the ranges to read.

```
      []B_SIZE "work/reference-bytes.bin"
6
```

### `[]R_EAD`

`Unit -> Char`, one argument.

A line typed at the keyboard (here, the line "a typed line"). At the
end of input it is an error, `io`; to read until the input ends, trap
it: `'{ @ -> []R_EAD @ } []T_RAP '{ e -> []R_ECOVER "<end>" }` gives
each line in turn, then `<end>`.

```
      []R_EAD @
a typed line
```

### `[]K_EY`

`Unit -> Key`, one argument.

One key, without Enter, as a Key (here, the key a): the terminal reads
it raw; in the live demo the program waits in the terminal pane. Keys
are named in the Terminal library (`"t:" u_se< "Terminal"`, then
`t:UP`, `t:ENTER`, ...) and compare with `=`.

```
      []K_EY @
a
```

### `[]K_CHAR`

`Key -> Char`, one argument.

A printing key's character, or nothing for a named key such as Up.

```
      []K_CHAR []K_EY @
a
```

### `[]K_NAMED`

`Int -> Key`, one argument.

Named key n (1 to 11: Up, Down, Left, Right, Enter, Escape, Backspace,
Tab, Delete, Home, End), for the Terminal library, which names them.

```
      []K_NAMED 1
UP
```

### `[]V_IEW`

`Char -> Box Char`, one argument.

Source text as the editor and the HTML export see it: a matrix of
boxed texts, a row per run of one class, two columns: the decorated
text (underlines drawn, as `xetal render` shows it) and the class
(`builtin`, `userfunc`, `libfunc`, `variable`, `lambdaarg`, `number`,
`exponent`, `string`, `symbol`, `quote`, `punct`, `unit`, `comment`,
`space`, `macro`, `error`). A program colors code in a picture or a
page from it, so the coloring never drifts from the language.

```
      []V_IEW "1 + r_ange n"
.>-------------------.
v .>.     .>-----.   |
| |1|     |number|   |
| '-'     '------'   |
| .>.     .>----.    |
| | |     |space|    |
| '-'     '-----'    |
| .>.     .>-----.   |
| |+|     |symbol|   |
| '-'     '------'   |
| .>.     .>----.    |
| | |     |space|    |
| '-'     '-----'    |
| .>----. .>------.  |
| |r̲ange| |builtin|  |
| '-----' '-------'  |
| .>.     .>----.    |
| | |     |space|    |
| '-'     '-----'    |
| .>.     .>-------. |
| |n|     |variable| |
| '-'     '--------' |
'e-------------------'
```

### `[]E_VENT`

`Unit -> Event`, one argument.

The next event from the host, as an Event: a tick of the clock, a
pointer down, move, up or click, a key, or `end` when there are no
more. The command line reads them one per line from standard input or
`--events FILE` (`tick 0.016`, `down 120 80`, `key Up`); in the live
demo the page gives ticks on each frame and the keys pressed. A program
that draws loops on them: `e := []E_VENT @`, update, `[]S_HOW`, again,
until `[]E_KIND e` is `end`. Here the next event is `down 120 80`.

```
      []E_VENT @
down 120 80
```

### `[]E_KIND`

`Event -> Char`, one argument.

What kind an event is, as text: `tick`, `down`, `move`, `up`, `click`,
`key`, `choose` (a choice in the host's controls, `[]E_AT` giving which
list and which item) or `end`.

```
      []E_KIND []E_VENT @
down
```

### `[]E_AT`

`Event -> Float`, one argument.

An event's numbers: `x y` for a pointer, the seconds since the last
tick for a tick, the list and the item for a choice, none for a key or
the end.

```
      []E_AT []E_VENT @
120.0 80.0
```

### `[]E_KEY`

`Event -> Key`, one argument.

A key event's key (`[]K_CHAR` reads its character); an error for the
other kinds. Here the events are `down 120 80` then `key a`.

```
      e := []E_VENT @; []K_CHAR []E_KEY []E_VENT @
a
      []E_KEY []E_VENT @
error[domain]: []E_KEY: a down event has no key
```

### `[]C_OLOR`

`Int -> Color`, one argument.

Color n (1 to 8: black, red, green, yellow, blue, magenta, cyan,
white), for the Terminal library, which names them (`t:RED`).

```
      []C_OLOR 2
RED
```

### `[]S_CALE`

`Int -> Scale`, one argument.

Color scale n for `[]N_GRID` (1 gray, 2 heat, 3 diverging), for the
Svg library, which names them (`v:HEAT`).

```
      []S_CALE 3
DIVERGING
```

### `[]F_G`

`Color -> Char -> Char`, two arguments.

Text in a foreground color: the text wrapped in the codes a terminal
(or the live demo's grid) colors it with; print it to see it. Here,
its length: five characters on each side of the text.

```
      t_ally ([]C_OLOR 2) []F_G "hi"
12
```

### `[]B_G`

`Color -> Char -> Char`, two arguments.

Text on a background color, as []F_G does the foreground.

```
      t_ally ([]C_OLOR 5) []B_G "hi"
12
```

### `[]B_OLD`

`Char -> Char`, one argument.

Text in bold (wrapped in its codes, as []F_G).

```
      t_ally []B_OLD "hi"
11
```

### `[]A_T`

`Int -> Char -> Char`, two arguments.

Text placed at a row and a column (1-origin), for a program that draws
a screen: the code moving the cursor there, then the text.

```
      t_ally 2 5 []A_T "hi"
8
```

### `[]C_LS`

`Unit -> Char`, one argument.

The text that clears the screen and moves the cursor home; print it.

```
      t_ally []C_LS @
7
```

### `[]T_E`

`Unit -> Int`, one argument.

The terminal's facts: rows, columns, 1 when output is a terminal, 1
when it does screen control (here, output to a file).

```
      []T_E @
24 80 0 0
```

### `[]E_RR`

`Char -> Char`, one argument.

Write a line to standard error (red in the live demo), and give the
text back.

```
      t_ally []E_RR "careful"
7
```

### `[]P_ANIC`

`Char -> Never`, one argument.

Stop the program with error[panic] and the text as its message (what
`@ p_anic< "..."` writes). Its result is Never, the type of what never
gives a value, so it stands where any value may; a function that only
panics is shown returning Never.

```
      1 + []P_ANIC "stop here"
error[panic]: stop here
```

### `[]S_IGNAL`

`Char -> Char -> Never`, two arguments.

Stop with an error of your own: the code on the left names the error
class, as xetal's own codes do (lowercase letters, digits and hyphens),
and the text on the right is its message. Uncaught, it ends the
program with exit status 1, like any error. Its result is Never, as
`[]P_ANIC`'s is.

```
      "too-wide" []S_IGNAL "the grid is at most 9 wide"
error[too-wide]: the grid is at most 9 wide
      "Bad Code" []S_IGNAL "not a code"
error[bad-code]: an error code is lowercase letters, digits and hyphens, got "Bad Code"
```

### `[]E_XIT`

`Int -> Never`, one argument.

Stop the program with an exit status, 0 to 255: `[]E_XIT 2`. An exit
is not an error. It prints nothing of its own, and `xetal` exits with
the status; the REPL and the live demo show `exit 2`. It unwinds as
an error does, so the cleanups of `[]E_NSURE` (and `f_inally<`) run,
but no `[]T_RAP` handler sees it. Its result is Never, as
`[]S_IGNAL`'s is, so it stands where any value may. A status outside 0
to 255 is error[bad-exit], an error a trap may catch.

```
      []E_XIT 256
error[bad-exit]: an exit status is 0 to 255, got 256
```

## Data files

A data file holds values, never code: a `.xtln` file (docs/xtln.md)
is X_eTaL's own notation for values, a strict subset of a program, or
a TOML file for tables of text. Nothing in either is run, and a file
holding anything but values is refused, naming its line. A program
reads one in three ways: `"d:" d_ata< "file.xtln"` imports it when the
program is compiled, as the library of its entries (`d:db`, and a
field as `"port" f_ield< "d:db"`); `[]X_GET` reads an entry when the
program runs, with the type the program gives, and `[]X_PUT` writes
one; `[]L_IST` and `[]T_ABLE` read lists and tables of text. From the
command line, `xetal data FILE` shows a file's entries (`--types`,
their types; `--json`, the file as JSON for another language's tools).

### `[]L_IST`

`Char -> Char -> Box Char`, two arguments.

A top-level list of strings in a TOML file, or an entry that is a
vector of texts in a `.xtln` file (docs/xtln.md), as boxed texts:
`"file" []L_IST "name"`. Strings only, and nothing in the file is run;
a missing list, a value that is not a list of strings, or a file that
does not read is error[bad-table], naming the file and the key. A relative
path is found beside the program (the file `xetal run` was given),
whichever file of it or of a library does the reading, so a program
reads its data from anywhere and may hand the path to a library (from
the working directory for `-e` text, as here).

```
      "reg/fixtures/table.toml" []L_IST "cols"
.>------------.
| .>. .>. .>. |
| |x| |y| |z| |
| '-' '-' '-' |
'e------------'
      "reg/fixtures/table.xtln" []L_IST "cols"
.>------------.
| .>. .>. .>. |
| |x| |y| |z| |
| '-' '-' '-' |
'e------------'
      "reg/fixtures/table.toml" []L_IST "count"
error[bad-table]: reg/fixtures/table.toml: count: not a list
```

### `[]T_ABLE`

`Box Char -> Box Char -> Box Char`, two arguments.

A table of tables in a TOML file, or an object of objects of texts in
a `.xtln` file, as a matrix of texts whose rows and columns follow two
top-level lists: `("file" "name") []T_ABLE ("rows" "cols")`; a cell
the file does not have is the empty text. The Rosetta stone reads its
idioms this way: `("data.xtln" "source") []T_ABLE ("idioms"
"languages")`.

```
      s_hape ("reg/fixtures/table.toml" "cells") []T_ABLE ("rows" "cols")
2 3
      1 s_elect ("reg/fixtures/table.toml" "cells") []T_ABLE ("rows" "cols")
.>--------------.
| .>-. .O. .>-. |
| |ax| | | |az| |
| '--' '-' '--' |
'e--------------'
      1 s_elect ("reg/fixtures/table.xtln" "cells") []T_ABLE ("rows" "cols")
.>--------------.
| .>-. .O. .>-. |
| |ax| | | |az| |
| '--' '-' '--' |
'e--------------'
```

### `[]X_GET`

`Any a => (Char, Char) -> a -> a`, two arguments.

An entry of a `.xtln` data file (docs/xtln.md), read when the program
runs: `("file.xtln", "entry") []X_GET example`. The value has the
example's type, which must be fixed where the program is compiled: in a
function that takes any type there it is an error, `xtln-type`. The
entry must have that type, the example's shape (a scalar, or an array
of the example's rank) and its field names, or it is an error naming
the file, the entry and what differs; the example's values are not
used. A relative file is found beside the program. Nothing in the file
is run: a file holding anything but values is refused, naming its line.

```
      ("demos/xtln/cases/settings.xtln", "db") []X_GET (("host", ""), ("port", 0), ("tls", 1 = 1))
(("host", "x.local"), ("port", 5432), ("tls", 0))
      ("demos/xtln/cases/settings.xtln", "grid") []X_GET 2 2 r_eshape 0
1 2 3
4 5 6
      ("demos/xtln/cases/settings.xtln", "version") []X_GET 0.5
error[xtln-type]: demos/xtln/cases/settings.xtln: entry `version`: the file has type Int, the program reads Float
```

### `[]X_PUT`

`Any a => Char -> (Char, a) -> Int`, two arguments.

Write an entry to a `.xtln` file in the canonical form:
`"file.xtln" []X_PUT ("entry", value)` replaces the entry of that name,
or comes after the others, and keeps the rest of the file; it gives the
file's length in characters. The value's type, fixed where the program
is compiled, says how an empty array is written (`0 r_eshape 0.0`).

```
      "work/reference-xput.xtln" []X_PUT ("scores", 0 r_eshape 0.0)
25
```

### `[]X_TEXT`

`(Char, Char) -> Char`, one argument.

An entry of a `.xtln` file as text, written as `.xtln` writes it,
whatever its type: what to read further (`n_umbers`) where a program
has no type to give.

```
      []X_TEXT ("work/reference-xput.xtln", "scores")
0 r_eshape 0.0
      []X_TEXT ("demos/xtln/cases/settings.xtln", "ragged")
(e_nclose 1 2 3) c_at (e_nclose 4 5) c_at e_nclose 0 r_eshape 0
```

### `[]X_READ`

`Any a => Char -> a -> a`, two arguments.

A value written as `.xtln` writes it, read from a text, not a file:
`text []X_READ example`, by the rules of `[]X_GET` (the type fixed where
the program is compiled, the example's shape and field names). The
text holds one value and no entry name; anything else is refused,
naming the line.

```
      "((\"host\", \"x.local\"), (\"port\", 5432))" []X_READ (("host", ""), ("port", 0))
(("host", "x.local"), ("port", 5432))
      "2 2 r_eshape 1 2 3 4" []X_READ 2 2 r_eshape 0
1 2
3 4
      "db := 5" []X_READ 0
error[xtln]: []X_READ: line 1: an entry, `name := value`: write the value alone, `5`
```

### `[]X_SHOW`

`Any a => a -> Char`, one argument.

A value as the text `[]X_PUT` writes for it, so that `[]X_READ` reads
it back: `([]X_SHOW v) []X_READ v` is `v`. The value's type, fixed where
the program is compiled, says how an empty array is written.

```
      []X_SHOW (("host", "x.local"), ("port", 5432))
(("host", "x.local"), ("port", 5432))
      []X_SHOW 0 r_eshape 0.0
0 r_eshape 0.0
```

## Errors caught

A trap runs a protected body and, when it stops with an error, a
handler (ER2). The body is a function of `@`; the handler takes the
Error and answers an Outcome of the body's type: recover with a value,
retry the body, halt and let the error go on, or continue from a
warning. The system macros write these for you: `"body" t_ry<
"handler"` (the error is `e` in the handler), `"codes" c_atch<
"outcome"`, `"body" f_inally< "cleanup"`, and in a handler `@ r_ecover<
"v"`, `@ r_etry< @`, `@ h_alt< @`, `@ c_ontinue< @`; `xetal doc
lib/System.xtlm` shows each with an example that runs.

### `[]T_RAP`

`Any a => (Unit -> a) -> (Error -> Outcome a) -> a`, two arguments.

Run the body; on any error, call the handler with it. The trap's value
is the body's, or what the handler recovers with.

```
      '{ @ -> []N_GET "no/such/file" } []T_RAP '{ e -> []R_ECOVER "" }

      '{ @ -> "mine" []S_IGNAL "oops" } []T_RAP '{ e -> []R_ECOVER []E_CODE e }
mine
      '{ @ -> 1 + 2 } []T_RAP '{ e -> []R_ECOVER 0 }
3
```

### `[]R_ECOVER`

`Any a => a -> Outcome a`, one argument.

The handler's answer: the trap's value is this one, of the body's type.

```
      '{ @ -> f_irst 0 t_ake 1 2 } []T_RAP '{ e -> []R_ECOVER -1 }
-1
```

### `[]H_ALT`

`Any a => Error -> Outcome a`, one argument.

The handler's answer: the error goes on as it was, from where it was
raised. A handler for one kind of error halts on the others.

```
      '{ @ -> "a" []S_IGNAL "b" } []T_RAP '{ e -> ([]E_CODE e) m_atch "io" ? []R_ECOVER 1; []H_ALT e }
error[a]: b
```

### `[]R_ETRY`

`Any a => Error -> Outcome a`, one argument.

The handler's answer: run the body again. After 1000 runs the trap
gives up with error[retry-limit].

```
      h:n! := 0; '{ @ -> h:n! := h:n! + 1; h:n! < 3 ? "again" []S_IGNAL "not yet"; h:n! } []T_RAP '{ e -> []R_ETRY e }
3
      '{ @ -> "a" []S_IGNAL "b" } []T_RAP '{ e -> []R_ETRY e }
error[retry-limit]: the body was retried 1000 times
```

### `[]E_CODE`

`Error -> Char`, one argument.

The code of a caught error (`mine` of error[mine]).

```
      '{ @ -> "mine" []S_IGNAL "oops" } []T_RAP '{ e -> []R_ECOVER []E_CODE e }
mine
```

### `[]E_MESSAGE`

`Error -> Char`, one argument.

The message of a caught error.

```
      '{ @ -> "mine" []S_IGNAL "oops" } []T_RAP '{ e -> []R_ECOVER []E_MESSAGE e }
oops
```

### `[]E_WHERE`

`Error -> Char`, one argument.

Where a caught error was raised, as errors print it: the span of
source text, `start..end`.

```
      '{ @ -> "mine" []S_IGNAL "oops" } []T_RAP '{ e -> []R_ECOVER []E_WHERE e }
76..99
```

### `[]W_ARN`

`Any a => a -> Box Char -> a`, two arguments.

An error the program can go on from (a warning): the left argument is
the value to go on with, of the type of the place the warning stands
in, and the right is the code and the message, a strand of two
strings. Uncaught, a warning is an error like a signal. A handler that
answers `[]C_ONTINUE` makes the program go on from the warning with
that value; the other answers unwind as they do for any error.

```
      '{ @ -> 10 + (0 []W_ARN "empty" "nothing to add") } []T_RAP '{ e -> []C_ONTINUE e }
10
      '{ @ -> 10 + (0 []W_ARN "empty" "nothing to add") } []T_RAP '{ e -> []R_ECOVER 99 }
99
      10 + (0 []W_ARN "empty" "nothing to add")
error[empty]: nothing to add
```

### `[]C_ONTINUE`

`Any a => Error -> Outcome a`, one argument.

The handler's answer to a warning: go on from it, with its value. The
handler runs where the warning was raised, before any cleanup between
it and the trap, so nothing has been undone. Halting a warning passes
it outward still a warning; continuing an error raised by `[]S_IGNAL`
is error[not-resumable], since it has no value to go on with.

```
      '{ @ -> '{ @ -> 10 + (0 []W_ARN "empty" "nothing") } []T_RAP '{ e -> []H_ALT e } } []T_RAP '{ e -> []C_ONTINUE e }
10
      '{ @ -> "a" []S_IGNAL "b" } []T_RAP '{ e -> []C_ONTINUE e }
error[not-resumable]: error[a] was raised by []S_IGNAL, not []W_ARN, so it has no value to go on with
```

### `[]E_NSURE`

`(Any a, Any b) => (Unit -> a) -> (Unit -> b) -> a`, two arguments.

Run the body, then the cleanup (a function of `@`), whether the body
gave a value or stopped with an error; the body's value, or its error
going on. The `f_inally<` macro writes it.

```
      '{ @ -> p_rint! 1; 2 } []E_NSURE '{ @ -> p_rint! "cleaned" }
1
cleaned
2
      '{ @ -> "x" []S_IGNAL "y" } []E_NSURE '{ @ -> p_rint! "cleaned" }
error[x]: y
```

## Macro hooks

What only the compiler knows, given to a macro body while a call is
expanded (lib/System.xtlm uses them; docs/literate/macros.org shows
macros). Anywhere else a hook is an error.

### `[]R_EJECT`

`Char -> Char -> Char`, two arguments.

Fail the macro call being expanded: the left text is a code and where
to report it (call, left or right), the right text the message.

```
      "bad-macro-argument right" []R_EJECT "no"
error[hook-outside-macro]: []R_EJECT is a macro hook: it works only in a macro body, while a call is expanded
```

### `[]S_TATEMENT`

`Truthy a => Unit -> a`, one argument.

Whether the call being expanded stands as a statement of its own.

```
      []S_TATEMENT @
error[hook-outside-macro]: []S_TATEMENT is a macro hook: it works only in a macro body, while a call is expanded
```

### `[]F_ILE`

`Unit -> Char`, one argument.

The file the call being expanded is written in (`@ f_ile< @`).

```
      []F_ILE @
error[hook-outside-macro]: []F_ILE is a macro hook: it works only in a macro body, while a call is expanded
```

### `[]L_INE`

`Unit -> Int`, one argument.

The line the call being expanded is written on (`@ l_ine< @`).

```
      []L_INE @
error[hook-outside-macro]: []L_INE is a macro hook: it works only in a macro body, while a call is expanded
```

### `[]I_NCLUDE`

`Char -> Char`, one argument.

The text of a file, by a relative path (`@ i_nclude< "data.txt"`):
beside the file the call being expanded is written in, then in each
directory of the environment variable `XETAL_INCLUDE`, in order
(separated by `:`), so a file a build makes, or one in a shared tree,
is included by the same relative path. An absolute path is refused.

```
      []I_NCLUDE "data.txt"
error[hook-outside-macro]: []I_NCLUDE is a macro hook: it works only in a macro body, while a call is expanded
```

### `[]C_FG`

`Truthy a => Char -> a`, one argument.

Whether a configuration fact holds: the platform (cli or web) or a flag
set with `xetal --cfg NAME` (`@ c_fg< "web"`).

```
      []C_FG "cli"
error[hook-outside-macro]: []C_FG is a macro hook: it works only in a macro body, while a call is expanded
```

### `[]G_ENSYM`

`Char -> Char`, one argument.

A fresh name for a macro's text: `[]G_ENSYM "t"` gives `g1:t`, then
`g2:t`, numbered in the order calls are expanded in the file, so a
macro can bind a name of its own around your text without capturing
yours; names a macro writes otherwise stay as written. The argument is
a plain name (`t`, `s_um`), else `bad-gensym`.

```
      []G_ENSYM "t"
error[hook-outside-macro]: []G_ENSYM is a macro hook: it works only in a macro body, while a call is expanded
```

## Graphics

A program computes what to draw as an array. Drawing is pure: the
picture comes back as text, an SVG document. Showing it is the effect.

### `[]G_RID`

`Eq a => a -> Char`, one argument.

An array as a picture, returned as SVG text: a vector as one row of
cells, a matrix as a grid, a rank-3 array as frames shown in turn.
Numbers that are all 0 or 1 draw their 1s dark; other numbers are
colored from the least (dark purple) to the greatest (yellow);
characters are drawn in their cells. A frame of more than 64 by 64
numbers is drawn as an image, a pixel per cell.

```
      []G_RID 1 0
<svg xmlns="http://www.w3.org/2000/svg" width="48" height="24" viewBox="0 0 48 24" role="img">
<rect width="48" height="24" fill="#f8fafc"/>
<rect x="0" y="0" width="24" height="24" fill="#1f2937"/>
<path d="M0 0H48M0 24H48M0 0V24M24 0V24M48 0V24" stroke="#cbd5e1" stroke-width="1" fill="none"/>
</svg>
```

### `[]N_GRID`

`Num a => Scale -> a -> Char`, two arguments.

Numbers on a grid, returned as SVG text: `s []N_GRID m` lays out a
vector, matrix or frames as `[]G_RID` does, fills each cell from the
color scale s (gray light to dark, heat dark purple to yellow,
diverging blue through white to red around 0) and writes its number
in it, in dark ink on a light fill and light ink on a dark one.

```
      ([]S_CALE 1) []N_GRID 0 9
<svg xmlns="http://www.w3.org/2000/svg" width="48" height="24" viewBox="0 0 48 24" role="img">
<rect width="48" height="24" fill="#f8fafc"/>
<rect x="0" y="0" width="24" height="24" fill="#f8fafc"/>
<text x="12" y="12" font-family="monospace" font-size="11" fill="#1f2937" text-anchor="middle" dominant-baseline="central">0</text>
<rect x="24" y="0" width="24" height="24" fill="#1f2937"/>
<text x="36" y="12" font-family="monospace" font-size="11" fill="#f8fafc" text-anchor="middle" dominant-baseline="central">9</text>
<path d="M0 0H48M0 24H48M0 0V24M24 0V24M48 0V24" stroke="#cbd5e1" stroke-width="1" fill="none"/>
</svg>
```

### `[]P_ATH`

`Num a => a -> Char`, one argument.

Points as a picture, returned as SVG text: 2 rows, x over y, joined in
order and fitted into a 400-pixel picture with y pointing up; a rank-3
array is frames of paths shown in turn.

```
      []P_ATH 2 3 r_eshape 0 1 2 0 1 0
<svg xmlns="http://www.w3.org/2000/svg" width="424" height="224" viewBox="0 0 424 224" role="img">
<rect width="424" height="224" fill="#f8fafc"/>
<polyline points="12,212 212,12 412,212" fill="none" stroke="#1f2937" stroke-width="1.5" stroke-linejoin="round"/>
</svg>
```

### `[]S_HOW`

`Char -> Char`, one argument.

Show a picture, and return it: the command line writes it to a
numbered file (`--draw DIR`, else `XETAL_DRAW`, else the current
directory), the browser shows it beside the program.

```
      9 t_ake []S_HOW []G_RID 1 0
<svg xmln
```
