//! Macro libraries (MC10, MC11, MC18, MC19): an import finds a library
//! and a macro library together; a macro library is loaded on its own
//! (its own imports first, its `m:` exports in its own hidden
//! namespace) and kept, so a call can run it. The system macro library,
//! `lib/System.xtlm` (built in), is loaded the same way before every
//! file, its `s:` macros called unprefixed.

use std::collections::HashMap;
use std::rc::Rc;

use xetal_base::Diagnostic;
use xetal_contract::{Contract, contracts_of};
use xetal_lookup::{Found, Pair};
use xetal_names::Import;
use xetal_sources::Sources;

use crate::MacroError;
use crate::expand::Loader;

/// The key of the system macro library (MC18).
pub(crate) const SYSTEM_KEY: &str = "std:System.xtlm";

/// A loaded macro library: the program its file makes (its libraries
/// first), its hidden namespace and its macros.
#[derive(Debug)]
pub struct MacroLib {
    pub sources: Sources,
    pub own: String,
    pub exports: Vec<String>,
    /// Per macro, its contract (`## binds:`, `## takes:`, `## uses:`, MC31).
    pub contracts: HashMap<String, Contract>,
}

/// Per alias letters: the macro library named.
pub(crate) type MacroAliases = HashMap<String, Rc<MacroLib>>;

impl Loader<'_> {
    /// The macro library `found`, loaded once.
    pub(crate) fn macro_library(&mut self, found: &Found) -> Result<Rc<MacroLib>, Box<MacroError>> {
        if let Some(lib) = self.macros.get(&found.key) {
            return Ok(lib.clone());
        }
        let mut inner = Loader {
            libs: self.libs,
            sources: Sources::default(),
            loaded: HashMap::new(),
            macros: HashMap::new(),
            chain: self.chain.clone(),
            library: true,
            expansion: None,
            system: self.system.clone(),
            data: HashMap::new(),
        };
        inner.load(found, false)?;
        for d in bare_helpers(found)
            .into_iter()
            .chain(inner.sources.warnings().iter().cloned())
        {
            self.sources.warn(d);
        }
        let (own, exports) = inner.loaded.remove(&found.key).unwrap_or_default();
        let contracts = contracts_of(&found.text).map_err(|diagnostic| {
            Box::new(MacroError {
                diagnostic,
                file: found.name.clone(),
                text: found.text.clone(),
                main: false,
            })
        })?;
        let lib = Rc::new(MacroLib {
            sources: inner.sources,
            own,
            exports,
            contracts,
        });
        self.macros.insert(found.key.clone(), lib.clone());
        Ok(lib)
    }

    /// Load the system macro library, before any file (MC19).
    pub(crate) fn load_system(&mut self) -> Result<(), Box<MacroError>> {
        let Some(text) = xetal_libs::standard_macros("System") else {
            return Ok(());
        };
        let found = Found {
            key: SYSTEM_KEY.into(),
            name: "std/System.xtlm".into(),
            text: text.into(),
        };
        self.system = Some(self.macro_library(&found)?);
        Ok(())
    }

    /// A macro library imported as `import` may not define a system
    /// macro (MC19).
    pub(crate) fn not_system(&self, lib: &MacroLib, import: &Import) -> Result<(), Diagnostic> {
        let system = self.system.as_ref().map_or(&[][..], |s| &s.exports[..]);
        match lib.exports.iter().find(|e| system.contains(e)) {
            None => Ok(()),
            Some(name) => {
                let message = format!(
                    "{name} is a system macro; a macro library may not define it (call the system one unprefixed)"
                );
                Err(Diagnostic::new("system-macro-redefined", message).with_span(import.span))
            }
        }
    }

    /// The data file `found`, imported with `d_ata<` as `import`, as the
    /// library of its entries and fields (XN10): read by the reader,
    /// written back by the canonical writer, its objects kept for
    /// `f_ield<`. A file imports data only with `d_ata<`, and `d_ata<`
    /// only a `.xtln` file.
    pub(crate) fn data_library(
        &mut self,
        found: Found,
        import: &Import,
    ) -> Result<Found, Diagnostic> {
        let lib = xetal_xtln_lib::library(&found.text, &found.name)
            .map_err(|why| Diagnostic::new("bad-data-file", why).with_span(import.span))?;
        self.data.insert(found.key.clone(), Rc::new(lib.objects));
        Ok(Found {
            text: lib.text,
            ..found
        })
    }

    /// The library and macro library an import names, if either exists
    /// and neither is being loaded.
    pub(crate) fn resolve(&self, import: &Import, file: &Found) -> Result<Pair, Diagnostic> {
        let data = import.spec.ends_with(".xtln");
        if data != import.data {
            let message = match data {
                true => format!(
                    "{:?} is a data file: import it with d_ata< (\"{}\" d_ata< {:?})",
                    import.spec, import.alias, import.spec
                ),
                false => format!(
                    "d_ata< imports a .xtln data file, not {:?}; a library is imported with u_se<",
                    import.spec
                ),
            };
            return Err(Diagnostic::new("bad-import", message).with_span(import.span));
        }
        let pair = self.libs.find_both(&import.spec, &file.name);
        if pair.0.is_none() && pair.1.is_none() {
            return Err(not_found(import, file));
        }
        for lib in pair.0.iter().chain(&pair.1) {
            if let Some(at) = self.chain.iter().position(|(k, _)| *k == lib.key) {
                let names: Vec<&str> = self.chain[at..].iter().map(|(_, n)| n.as_str()).collect();
                let message = format!("import cycle: {} -> {}", names.join(" -> "), lib.name);
                return Err(Diagnostic::new("import-cycle", message).with_span(import.span));
            }
        }
        Ok(pair)
    }
}

/// Neither file of `import` exists.
fn not_found(import: &Import, file: &Found) -> Diagnostic {
    let place = match file.name.as_str() {
        "-e" => "in the current directory".to_string(),
        name => format!("beside {name}"),
    };
    let spec = &import.spec;
    let message = match spec.contains('/')
        || [".xtl", ".xtlm", ".xtln"].iter().any(|e| spec.ends_with(e))
    {
        true => format!("no library {spec:?} (looked {place})"),
        false => format!(
            "no library {spec:?} (looked for {spec}.xtl and {spec}.xtlm {place}, in userlibs/, in XETAL_PATH and among the standard libraries)"
        ),
    };
    Diagnostic::new("library-not-found", message).with_span(import.span)
}

/// A macro library's bare top-level functions (PN2: deprecated, `h:`),
/// as warnings placed `FILE:LINE:COLUMN`: a line at brace depth 0 that
/// starts with an unprefixed function name and `:=`.
fn bare_helpers(found: &Found) -> Vec<Diagnostic> {
    let mut depth = 0i32;
    let mut out = Vec::new();
    for (row, line) in found.text.lines().enumerate() {
        let code = line.split('"').step_by(2).collect::<String>();
        let code = code.split('#').next().unwrap_or("");
        let name = line.split(" :=").next().unwrap_or("");
        let function = name.contains('_')
            && !name.contains(':')
            && name.starts_with(|c: char| c.is_ascii_lowercase());
        if depth == 0 && line.contains(" :=") && function && !name.contains(' ') {
            let message = format!(
                "write h:{name}; bare top-level functions in a library are deprecated (xetal migrate FILE rewrites them) at {}:{}:1",
                found.name,
                row + 1
            );
            out.push(Diagnostic::warning("deprecated-private", message));
        }
        depth += code.matches('{').count() as i32 - code.matches('}').count() as i32;
    }
    out
}
