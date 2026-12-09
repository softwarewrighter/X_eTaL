# Idiom lints: the audit

An idiom lint flags code that is right but written the long way. Each
candidate was held to four tests before it became a lint:

1. An exact rewrite: the same result, type and errors for every input.
   When a lint would have to guess what was meant, the pattern stays an
   entry in `docs/idioms.md` instead.
2. Clearly better: shorter, or clearer to most readers. A choice that
   reasonable people make differently does not qualify.
3. Off by default: level `allow`, in the `idiom` group. The sibling
   repositories fail their gates on warnings, so a warning would break
   them the day they move their X_eTaL pin. Turn the group on with
   `xetal lint -W idiom`.
4. Explained: `xetal lint --explain NAME` shows the code before and
   after, and why.

Counts are occurrences in the tracked `.xtl` and `.xtlm` files of
X_eTaL and its 18 sibling repositories that were cloned for the audit,
X_eTaL-video included (a text scan; comments skipped).

| Candidate | Suggest | Exact? | Count | Verdict |
| --------- | ------- | ------ | ----- | ------- |
| Number literals joined with `c_at` (`512 c_at 512`) | side by side, `512 512` | yes: the same vector, Int or Float as a strand types it (`1 c_at 2.5` and `1 2.5` are both `1.0 2.5`) | 138 in 16 repositories | `literal-cat` |
| `p_ower` with a literal count and a named function (`3 'n_eg p_ower x`) | the superscript, `n_eg^3 x` | yes: D-7 says a literal count is a superscript and `p_ower` is for a computed one; a count of 0 is the identity both ways; a negative literal count is not reported | 75 in 12 | `literal-power` |
| `e_ach` with a function that already works item by item (`'n_eg e_ach v`, `a '+ e_ach b`, `'{ _r * 2 } e_ach v`) | the function on the array, `n_eg v`, `a + b`, `v * 2` | yes, errors included: a dyadic `e_ach` extends a single value and refuses shapes that differ, as `+` does; division by zero fails the same way | 8 in 2 | `each-item-by-item` (few uses, all in teaching code, but the rewrite is exact and shorter) |
| The identity lambda `{ x -> x }` | `'i_d` | yes | | already `redundant-lambda` |
| Composing with the identity (`'f 'i_d c_ompose`) | `'f` | yes | 0 | dropped: never written |
| A lambda that chains named functions (`'{ b -> t_ally d_isclose b }`) | the atop train `'[t_ally d_isclose]` | for two functions only: three or more in a train make a fork, not a chain | 94 as quoted operands, in 8 | dropped: lambda or train is the style choice the bar excludes, and the rewrite is not uniform |

What the scan cannot tell apart (a `c_at` whose operands are a macro's
text, say) the lint decides on Core after the program has lowered, so a
lint finds only what is literally there.
