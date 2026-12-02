//! The footer, as the other live demos show it: copyright, license,
//! the repositories (a dialog listing every X_eTaL repository with its
//! code and its live demos, from repos.tsv), the literate documents,
//! the poster, the Rosetta stone, and where and when this build was
//! made (from build.rs). A page below the site's root (the stone's, at
//! rosetta/) gives the prefix that reaches the root.

use yew::prelude::*;

pub(crate) const REPOSITORY: &str = "https://github.com/softwarewrighter/X_eTaL";

fn sep() -> Html {
    html! { <span class="sep">{ "\u{00b7}" }</span> }
}

/// The footer of a page at the site's root (the live demo).
pub fn footer() -> Html {
    footer_at("")
}

/// The footer of a page `prefix` below the site's root (`"../"` for a
/// page one directory down), its links reaching the root through it.
pub fn footer_at(prefix: &str) -> Html {
    let at = |path: &str| format!("{prefix}{path}");
    html! {
        <footer>
            <span>{ "Copyright (c) 2026 Michael A Wright" }</span>{ sep() }
            <span>{ "MIT License" }</span>{ sep() }
            <button class="link" popovertarget="repos" title="Every X_eTaL repository and its live demos">
                { "Repositories" }
            </button>{ sep() }
            <a href={at("index.html")}>{ "Live editor" }</a>{ sep() }
            <a href={at("rosetta/index.html")}>{ "Rosetta stone" }</a>{ sep() }
            <a href={at("literate/index.html")} target="_blank">{ "Literate docs" }</a>{ sep() }
            <a href={at("poster/index.html")} target="_blank">{ "Syntax poster" }</a>{ sep() }
            <span title="Built on this host, from this commit, at this time">{ format!(
                "Build ({} {} {})",
                env!("BUILD_HOST"),
                env!("BUILD_SHA"),
                env!("BUILD_TIMESTAMP")
            ) }</span>
            { repos() }
        </footer>
    }
}

/// The X_eTaL repositories (repos.tsv): owner, name, group and what it
/// is, in the order listed.
pub fn repositories() -> Vec<[&'static str; 4]> {
    include_str!("repos.tsv")
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let mut fields = line.split('\t');
            Some([
                fields.next()?,
                fields.next()?,
                fields.next()?,
                fields.next()?,
            ])
        })
        .collect()
}

/// The Repositories dialog: a popover (the browser opens it from the
/// footer's button and closes it on Escape or a click outside), a
/// table of every repository with links to its code and its demos,
/// grouped as repos.tsv groups them.
fn repos() -> Html {
    let mut group = "";
    let rows = repositories().into_iter().map(|[owner, name, kind, what]| {
        let head =
            (kind != group).then(|| html! { <tr class="group"><th colspan="3">{ kind }</th></tr> });
        group = kind;
        let code = format!("https://github.com/{owner}/{name}");
        let site = format!("https://{owner}.github.io/{name}/");
        html! {
            <>
                { head.unwrap_or_default() }
                <tr>
                    <td class="name">{ name }</td>
                    <td>{ what }</td>
                    <td class="links">
                        <a href={code} target="_blank">{ "repo" }</a>{ " " }
                        <a href={site} target="_blank">{ "demos" }</a>
                    </td>
                </tr>
            </>
        }
    });
    html! {
        <div id="repos" class="repos" popover="auto" role="dialog" aria-label="X_eTaL repositories">
            <button class="close" popovertarget="repos" popovertargetaction="hide" title="Close (Escape)">
                { "\u{00d7}" }
            </button>
            <h1>{ "X_eTaL repositories" }</h1>
            <p>{ "The language and everything written in it: each repository's code, and its live demos." }</p>
            <div class="scroll"><table>{ for rows }</table></div>
        </div>
    }
}
