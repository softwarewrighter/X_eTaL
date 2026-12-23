//! Libraries: their names in the string after `u_se<`, and the exports
//! of one the text imports, after its alias.

use crate::names::{defined, offered};
use crate::word::{Candidate, Context, Kind};

/// The standard libraries, the standard macro libraries and the saved
/// files whose names start with `prefix` (case aside).
pub(crate) fn libraries(prefix: &str, ctx: &Context) -> Vec<Candidate> {
    let lower = prefix.to_lowercase();
    let one = |name: &str, what: &str| Candidate::of(name, what, Kind::Library);
    let standard = xetal_libs::LIBRARIES
        .iter()
        .map(|(n, _)| one(n, "standard library"));
    let macros = xetal_libs::MACROS
        .iter()
        .map(|(n, _)| one(n, "standard macro library"));
    let files = ctx.files.iter().filter_map(|f| {
        let name = f.strip_suffix(".xtl").or_else(|| f.strip_suffix(".xtlm"))?;
        Some(one(name, "your file"))
    });
    standard
        .chain(macros)
        .chain(files)
        .filter(|c| c.label.to_lowercase().starts_with(&lower))
        .collect()
}

/// The library `text` imports as `alias` (`"x:" u_se< "Stats"`), if any.
fn imported(text: &str, alias: &str) -> Option<String> {
    imports(text)
        .find(|(a, _)| a == alias)
        .map(|(_, name)| name)
}

/// Each `"alias:" u_se< "Name"` of `text`: the alias and the name.
fn imports(text: &str) -> impl Iterator<Item = (String, String)> + '_ {
    text.lines().filter_map(|line| {
        let rest = line.trim_start().strip_prefix('"')?;
        let (alias, rest) = rest.split_once(":\"")?;
        let rest = rest.trim_start().strip_prefix("u_se<")?.trim_start();
        let name = rest.strip_prefix('"')?.split('"').next()?;
        Some((alias.to_string(), name.to_string()))
    })
}

/// A word that starts an alias (2.1): the aliases the text and the
/// session import, as `st:`, and in a library file its own `l:` and
/// `h:`.
pub(crate) fn aliases(text: &str, session: &str, word: &str) -> Vec<Candidate> {
    let library = defined(text).iter().any(|(n, _)| n.starts_with("l:"));
    let own = [
        ("l", "this library's exports"),
        ("h", "this file's private names"),
    ];
    let own = own
        .iter()
        .filter(|_| library)
        .map(|(a, w)| (a.to_string(), w.to_string()));
    imports(session)
        .chain(imports(text))
        .chain(own)
        .filter(|(alias, _)| alias.starts_with(word))
        .map(|(alias, what)| Candidate::of(&format!("{alias}:"), what, Kind::Alias))
        .collect()
}

/// The first line of the `##` doc comment block just above line number
/// `line` (from 1), if there is one.
pub(crate) fn doc_above(lines: &[&str], line: usize) -> Option<String> {
    let block: Vec<&&str> = lines[..line.saturating_sub(1)]
        .iter()
        .rev()
        .take_while(|l| l.trim_start().starts_with("##"))
        .collect();
    let first = block.last()?;
    Some(first.trim().trim_start_matches('#').trim().to_string())
}

/// The exports of the library `alias` names, as `alias:name`, matching
/// `rest` (what is typed after the colon); each with its doc line when
/// the definition has one, else the library's name.
pub(crate) fn exports(text: &str, alias: &str, rest: &str, ctx: &Context) -> Vec<Candidate> {
    let found = imported(text, alias).or_else(|| imported(ctx.session, alias));
    let Some(library) = found else {
        return Vec::new();
    };
    let Some(source) = (ctx.library)(&library) else {
        return Vec::new();
    };
    let lines: Vec<&str> = source.lines().collect();
    defined(&source)
        .into_iter()
        .filter_map(|(name, line)| {
            let export = name
                .strip_prefix("l:")
                .or_else(|| name.strip_prefix("m:"))?;
            let doc = doc_above(&lines, line);
            let aliased = format!("{alias}:{export}");
            let doc = doc.unwrap_or_else(|| library.clone());
            offered(&aliased, &format!("{alias}:{rest}"))
                .then(|| Candidate::of(&aliased, doc, Kind::Export))
        })
        .collect()
}
