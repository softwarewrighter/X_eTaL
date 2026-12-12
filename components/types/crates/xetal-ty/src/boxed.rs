//! Boxes, tuples and classes (A7, B14): only Eq admits a box, and a box is in
//! Eq when what it holds is, so the class passes on to the item type.

use xetal_base::{Diagnostic, Span};

use crate::Classes;
use crate::ty::Type;
use crate::unify::Unifier;

impl Unifier {
    /// A box or a tuple is in a class when what it holds is: pass the
    /// classes on to each part. `Never` is not passed on: a variable
    /// bound to a box or a tuple met a type that gives a value, so it
    /// is lost there, as `Classes::union` loses it (D246).
    pub(crate) fn constrain(
        &mut self,
        t: &Type,
        classes: Classes,
        span: Span,
    ) -> Result<(), Diagnostic> {
        let classes = classes.union(Classes::default());
        if classes == Classes::default() {
            return Ok(());
        }
        let fresh = self.fresh_in(classes);
        self.unify(&fresh, t, span)
    }
}
