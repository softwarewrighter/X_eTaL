The Byte type (T12, D249), test-first: Type::Byte in Eq, Ord, Match
and Bits, not Num; Value::Byte(u8) and Kind::Byte (arrays of any rank,
00 padding); hex printing; i_nt, b_yte (checked), b_yteWrap; the B34
bit operations on Bytes (logical right shift, counts 0 to 8); Byte
comparisons, search and order. 16 new spec cases (12 rejections),
reference section Bytes, tour section (tour goldens rebased),
xetal-strings.md, ST6 amended. Checks: fmt, build, clippy and tests
for base, types, bits, eval, search, step, debug, web, cli (clippy also
system, xtln, hof, radix, axes, draw, lint); sw-checklist 470/0; locks;
spelling. Files of bytes remain step 280.
