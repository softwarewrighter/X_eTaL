//! Class constraints on type variables (T5, T8), from one table: a
//! class is a name, the base types it admits and the phrase for errors.

use crate::ty::Type;

struct Class {
    name: &'static str,
    admits: fn(&Type) -> bool,
    phrase: &'static str,
}

const TABLE: [Class; 9] = [
    Class {
        name: "Num",
        admits: |t| matches!(t, Type::Int | Type::Float),
        phrase: "a number",
    },
    Class {
        name: "Truthy",
        admits: |t| matches!(t, Type::Bool | Type::Int),
        phrase: "Bool or Int",
    },
    Class {
        name: "Eq",
        admits: |t| {
            matches!(
                t,
                Type::Int
                    | Type::Float
                    | Type::Bool
                    | Type::Char
                    | Type::Byte
                    | Type::Box(_)
                    | Type::Named(_)
            )
        },
        phrase: "Int, Float, Bool, Char or Byte",
    },
    Class {
        name: "Ord",
        admits: |t| matches!(t, Type::Int | Type::Float | Type::Char | Type::Byte),
        phrase: "a number, Char or Byte",
    },
    // What m_atch compares (TU7): what Eq admits, and tuples, part by
    // part (the parts are constrained as a box's item is).
    Class {
        name: "Match",
        admits: |t| {
            matches!(
                t,
                Type::Int
                    | Type::Float
                    | Type::Bool
                    | Type::Char
                    | Type::Byte
                    | Type::Box(_)
                    | Type::Named(_)
                    | Type::Tuple(_)
            )
        },
        phrase: "Int, Float, Bool, Char, Byte or a tuple of them",
    },
    // An array of any rank (T7): anything but a tuple (TU5). Every
    // variable of a built-in's signature is one unless written `Any a`
    // (TU9); never printed, since a bare variable means an array.
    Class {
        name: "Arr",
        admits: |t| !matches!(t, Type::Tuple(_)),
        phrase: "an array",
    },
    // What never gives a value (T11): what only a diverging expression
    // has constrained (`[]P_ANIC`'s result). It admits every type, and
    // it is lost when the variable meets one without it, so a branch
    // that stops fits beside any other; a variable that keeps it to
    // the end is printed `Never`.
    Class {
        name: "Never",
        admits: |_| true,
        phrase: "anything",
    },
    // What a command is given as its standard input (QD12): nothing
    // (`@`) or a text.
    Class {
        name: "Input",
        admits: |t| matches!(t, Type::Unit | Type::Char),
        phrase: "@ or a text",
    },
    // What the bit operations take (B34): the 64-bit Int and the Byte
    // (T12). The table's eighth and last slot.
    Class {
        name: "Bits",
        admits: |t| matches!(t, Type::Int | Type::Byte),
        phrase: "Int or Byte",
    },
];

/// The class spelled in signatures for a variable that may be any
/// value, tuples included: no class at all.
pub const ANY: &str = "Any";

/// The base types a class may admit.
const BASE: [Type; 5] = [Type::Int, Type::Float, Type::Bool, Type::Char, Type::Byte];

/// The types that tell classes apart: the base types and a tuple.
const PROBES: [Type; 6] = [
    Type::Int,
    Type::Float,
    Type::Bool,
    Type::Char,
    Type::Byte,
    Type::Tuple(Vec::new()),
];

/// The classes a type variable must belong to (a set, one bit per row
/// of the table).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Classes(u16);

impl Classes {
    /// The class spelled `name` (`Num`, `Truthy`, `Eq`, `Ord`, `Match`, `Bits`).
    pub fn named(name: &str) -> Option<Classes> {
        if name == ANY {
            return Some(Classes::default());
        }
        TABLE
            .iter()
            .position(|c| c.name == name)
            .map(|i| Classes(1 << i))
    }

    /// Both sets of classes; `Never` stays only when both have it (a
    /// variable that met anything but a diverging expression may give
    /// a value).
    pub fn union(self, other: Classes) -> Classes {
        let never = Classes::named("Never").unwrap_or_default().0;
        match (self.0 & never, other.0 & never) {
            (0, 0) => Classes(self.0 | other.0),
            (a, b) if a == b => Classes(self.0 | other.0),
            _ => Classes((self.0 | other.0) & !never),
        }
    }

    fn rows(self) -> impl Iterator<Item = &'static Class> {
        TABLE
            .iter()
            .enumerate()
            .filter(move |(i, _)| self.0 & (1 << i) != 0)
            .map(|(_, c)| c)
    }

    /// The names of its classes, in table order, leaving out a class
    /// another one implies (every number is ordered: `Num a` implies
    /// `Ord a` and `Eq a`).
    /// `Arr` is never named and implies nothing (it admits what Eq
    /// does), and a variable with no class is `Any`.
    pub fn names(self) -> impl Iterator<Item = &'static str> {
        let implied = move |c: &Class| {
            self.rows().any(|d| {
                d.name != c.name
                    && d.name != "Arr"
                    && PROBES.iter().all(|t| !(d.admits)(t) || (c.admits)(t))
            })
        };
        let any = (self == Classes::default()).then_some(ANY);
        let named = self.rows().filter(move |c| !implied(c) && c.name != "Arr");
        any.into_iter().chain(named.map(|c| c.name))
    }

    /// What a box passes on to its item: the classes but `Arr`, since a
    /// box may hold a tuple (TU8).
    pub fn held(self) -> Classes {
        let arr = Classes::named("Arr").unwrap_or_default();
        Classes(self.0 & !arr.0)
    }

    pub fn admits(self, t: &Type) -> bool {
        self.rows().all(|c| (c.admits)(t))
    }

    /// What a member looks like, for a mismatch message about `t`.
    /// Classes that no base type satisfies together (a number that is
    /// also a command's input) are described by those `t` fails.
    pub fn describe(self, t: &Type) -> String {
        let fits: Vec<Type> = BASE.into_iter().filter(|t| self.admits(t)).collect();
        let failed = || self.rows().filter(|c| !(c.admits)(t));
        match (self.rows().count(), &fits[..]) {
            (1, _) => self.rows().map(|c| c.phrase).collect(),
            (_, []) => failed().map(|c| c.phrase).collect::<Vec<_>>().join(" and "),
            (_, [Type::Int, Type::Float]) => "a number".into(),
            _ => fits
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" or "),
        }
    }
}
