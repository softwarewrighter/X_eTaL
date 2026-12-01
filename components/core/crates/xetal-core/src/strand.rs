//! Strand items: a number stays as it is; a string in a strand is
//! enclosed, so a strand of strings is a nested vector (B14). Tuple
//! parts are lowered as they are (TU1). And which variable names may
//! be bound where, and where they live (a library's globals, PN4).

use xetal_base::{Diagnostic, Span};
use xetal_syntax::{Expr as Surface, ExprKind};

use crate::lower::{Lower, err};
use xetal_ir::{Expr, Kind};

impl Lower {
    /// The items of a strand (`strand`) or the parts of a tuple, lowered.
    pub(crate) fn parts(
        &mut self,
        items: &[Surface],
        strand: bool,
    ) -> Result<Vec<Expr>, Diagnostic> {
        items
            .iter()
            .map(|x| {
                if strand {
                    self.strand_item(x)
                } else {
                    self.expr(x)
                }
            })
            .collect()
    }

    pub(crate) fn strand_item(&mut self, e: &Surface) -> Result<Expr, Diagnostic> {
        let item = self.expr(e)?;
        if !matches!(e.kind, ExprKind::Str(_)) {
            return Ok(item);
        }
        let f = self.node(e.span, Kind::Prim("e_nclose".into()));
        Ok(self.node(e.span, Kind::App(Box::new(f), Box::new(item))))
    }
}

/// The bound name of variable `v` (`top`: at a file's top level).
pub(crate) fn var_name(v: &xetal_lex::Var, top: bool, span: Span) -> Result<String, Diagnostic> {
    let mark = if v.mutable { "!" } else { "" };
    let fresh = crate::train::fresh(&v.ns);
    if v.ns.is_none() || (!fresh.is_empty() && !top) {
        return Ok(format!("{fresh}{}{mark}", v.name));
    }
    // A library's exports and helpers at its top level; a `!` one (a
    // library's global) keeps its mark, and is assigned in the library's
    // functions too, as a program's own `n!` is.
    if (hidden(&v.ns) || v.ns.as_deref() == Some("h")) && (top || v.mutable) {
        return Ok(format!(
            "{}:{}{mark}",
            v.ns.as_deref().unwrap_or(""),
            v.name
        ));
    }
    let message = match v.ns.as_deref() {
        Some(_) if !top && (hidden(&v.ns) || v.ns.as_deref() == Some("h")) => {
            "a prefixed name is bound once, at its file's top level: write it with ! there to change it in a function"
        }
        _ => "a plain variable takes no namespace prefix; libraries export with l:",
    };
    Err(err("bad-binding", span, message))
}

/// A namespace the macro phase gives a library (uppercase: `LA`, `PA`);
/// aliases are lowercase, so no program can write one.
pub(crate) fn hidden(ns: &Option<String>) -> bool {
    ns.as_deref()
        .is_some_and(|n| n.starts_with(|c: char| c.is_ascii_uppercase()))
}

/// Whether a bound name lives in scope rather than as a global
/// definition: a plain variable, or a `!` variable of any namespace (a
/// library's global, assigned as a program's own `n!` is); a function
/// marked `!` (it has a `_`) stays a definition.
pub(crate) fn scoped(name: &str) -> bool {
    !name.contains(':') || (name.ends_with('!') && !name.contains('_'))
}

/// Whether `name := ...` changes a variable already bound rather than
/// binding a new one (M2, M6): only a `!` name does. A prefixed one
/// (`h:n!`) is its file's global wherever it is assigned; a plain one
/// in a function only when that function, or one around it, binds it
/// (else it is the function's own new local, beside any global of the
/// same name); at the top level, when the top level binds it.
pub(crate) fn assigns(scopes: &[std::collections::HashSet<String>], name: &str) -> bool {
    let within = match scopes.split_first() {
        Some((_, inner)) if !inner.is_empty() && !name.contains(':') => inner,
        _ => scopes,
    };
    name.ends_with('!') && within.iter().any(|s| s.contains(name))
}
