//! The starting texts: a small library of each kind and the program
//! lines that use it (after its import).

use crate::Kind;

const TWICE: &str = "\
## A macro library: a macro is a function of the source text on each
## side of its call (@ for none), and the text it gives replaces the
## call. Its exports are m: names ending in <.
## The statement on the right, twice.
m:t_wice< := { @ b -> b c_at \"; \" c_at b }
";

const MEANS: &str = "\
## A library of functions: its l: names are exported, its h: names
## are its own.
## The mean of a vector.
l:m_ean := { v -> (h:t_otal v) / t_ally v }
h:t_otal := { v -> '+ r_/ v }
";

/// The name, the library's text and the program after its import.
pub(crate) fn texts(kind: Kind) -> (&'static str, &'static str, &'static str) {
    match kind {
        Kind::Macros => (
            "Twice",
            TWICE,
            "n! := 1\n@ n:t_wice< c\"n! := n! * 10\"\nn!\n",
        ),
        Kind::Functions => ("Means", MEANS, "n:m_ean 1 2 3 4\n"),
    }
}
