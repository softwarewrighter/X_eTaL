//! The demos the live demo offers, built in: the tour first, then an
//! empty editor, then every demo by its path under demos/.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Demo {
    pub name: &'static str,
    pub text: &'static str,
}

macro_rules! demos {
    ($($name:literal),* $(,)?) => {
        &[
            Demo { name: "tour.xtl", text: include_str!("../../../../../demos/tour.xtl") },
            Demo { name: "(empty)", text: "" },
            $(Demo {
                name: $name,
                text: include_str!(concat!("../../../../../demos/", $name)),
            }),*
        ]
    };
}

/// The first is shown when the page opens; the second is an empty
/// editor, to type into as at a REPL. The rest are listed here in
/// alphabetical order (a test keeps them so), and Open sorts them too.
pub const DEMOS: &[Demo] = demos![
    "apply.xtl",
    "arrays.xtl",
    "classics/automaton.xtl",
    "classics/bases.xtl",
    "classics/closure.xtl",
    "classics/collatz.xtl",
    "classics/duck.xtl",
    "classics/factorial.xtl",
    "classics/fibonacci.xtl",
    "classics/gcd.xtl",
    "classics/hanoi.xtl",
    "classics/histogram.xtl",
    "classics/life-drawn.xtl",
    "classics/magic.xtl",
    "classics/mandelbrot.xtl",
    "classics/mastermind-play.xtl",
    "classics/mastermind.xtl",
    "classics/matmul.xtl",
    "classics/mini-apl.xtl",
    "classics/pascal.xtl",
    "classics/primes.xtl",
    "classics/queens.xtl",
    "classics/quicksort.xtl",
    "classics/rle.xtl",
    "classics/roman.xtl",
    "classics/sequences.xtl",
    "classics/shortest.xtl",
    "classics/sieve.xtl",
    "classics/sorting.xtl",
    "classics/truth.xtl",
    "classics/turtle.xtl",
    "classics/wordfreq.xtl",
    "combinators.xtl",
    "factorial.xtl",
    "hello-library.xtl",
    "higher-order.xtl",
    "keys.xtl",
    "leetcode/numbers-in-string.xtl",
    "life.xtl",
    "macros.xtl",
    "magmas.xtl",
    "monads.xtl",
    "rosetta/cube.xtl",
    "stats.xtl",
    "tacit.xtl",
    "tttml-play.xtl",
    "tttml-train.xtl",
    "tttml.xtl",
    "user-macros.xtl",
];
