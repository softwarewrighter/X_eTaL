//! The messages between the page and the worker, and how the page
//! reaches the worker.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub src: String,
    pub seed: u64,
    pub mode: Mode,
    /// Print every array result boxed (the Boxed toggle, `--box`).
    pub boxed: bool,
    /// The pictures are frames of an animation: each replaces the last
    /// (posted as `Event::Frame`), so a long run never piles them up.
    pub frames: bool,
    pub files: Vec<(String, String)>,
}

/// How to run: the output alone, or as a notebook (each statement shown
/// before its output), the whole program or up to statement k.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Run,
    Notebook(Option<usize>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Out(String),
    Err(String),
    Picture(String),
    Wrote(String, String),
    Done,
    /// A statement's source, in a notebook, just before it runs.
    Source(String),
    /// The worker is listening: the page sends it the program now (a
    /// message sent before would be lost while its wasm loads).
    Ready,
    /// The program waits at `[]R_EAD` for a typed line (D50).
    Waiting,
    /// The program waits at `[]K_EY` for one key.
    WaitingKey,
    /// The program waits at `[]E_VENT` for an event's line (RS1).
    WaitingEvent,
    /// A frame of an animation (a run with `frames`): it replaces the last.
    Frame(String),
    /// In a notebook, at its end, a name statement n (from 1) bound, as
    /// the line shown under the statement (D247).
    Bound(usize, String),
}

/// Fields as `LEN:TEXT`, one after another (LEN in bytes), so any text
/// at all survives the trip.
pub(crate) fn frame(fields: &[&str]) -> String {
    fields.iter().map(|f| format!("{}:{f}", f.len())).collect()
}

/// The fields of a framed message, or None when it is not one.
pub(crate) fn fields(mut text: &str) -> Option<Vec<&str>> {
    let mut out = Vec::new();
    while !text.is_empty() {
        let (len, rest) = text.split_once(':')?;
        let len: usize = len.parse().ok()?;
        out.push(rest.get(..len)?);
        text = &rest[len..];
    }
    Some(out)
}

impl Request {
    pub fn encode(&self) -> String {
        let mode = match self.mode {
            Mode::Run => "r".into(),
            Mode::Notebook(None) => "n".into(),
            Mode::Notebook(Some(k)) => format!("n{k}"),
        };
        let seed = self.seed.to_string();
        let boxed = match (self.boxed, self.frames) {
            (true, true) => "bf",
            (true, false) => "b",
            (false, true) => "f",
            (false, false) => "-",
        };
        let mut all = vec![self.src.as_str(), seed.as_str(), mode.as_str(), boxed];
        all.extend(
            self.files
                .iter()
                .flat_map(|(p, t)| [p.as_str(), t.as_str()]),
        );
        frame(&all)
    }

    pub fn decode(text: &str) -> Option<Request> {
        let f = fields(text)?;
        let (src, seed, files) = (f.first()?, f.get(1)?, f.get(4..)?);
        let flags = *f.get(3)?;
        let (boxed, frames) = (flags.contains('b'), flags.contains('f'));
        let mode = match f.get(2)?.strip_prefix('n') {
            None => (*f.get(2)? == "r").then_some(Mode::Run)?,
            Some("") => Mode::Notebook(None),
            Some(k) => Mode::Notebook(Some(k.parse().ok()?)),
        };
        (files.len() % 2 == 0).then(|| Request {
            src: src.to_string(),
            seed: seed.parse().unwrap_or(0),
            mode,
            boxed,
            frames,
            files: files
                .chunks(2)
                .map(|c| (c[0].into(), c[1].into()))
                .collect(),
        })
    }
}

impl Event {
    pub fn encode(&self) -> String {
        match self {
            Event::Out(t) => frame(&["o", t]),
            Event::Err(t) => frame(&["e", t]),
            Event::Picture(t) => frame(&["p", t]),
            Event::Wrote(p, t) => frame(&["w", p, t]),
            Event::Done => frame(&["d"]),
            Event::Ready => frame(&["r"]),
            Event::Source(t) => frame(&["s", t]),
            Event::Waiting => frame(&["a"]),
            Event::WaitingKey => frame(&["k"]),
            Event::WaitingEvent => frame(&["v"]),
            Event::Frame(svg) => frame(&["F", svg]),
            Event::Bound(n, line) => frame(&["b", &n.to_string(), line]),
        }
    }

    pub fn decode(text: &str) -> Option<Event> {
        match fields(text)?.as_slice() {
            ["o", t] => Some(Event::Out(t.to_string())),
            ["e", t] => Some(Event::Err(t.to_string())),
            ["p", t] => Some(Event::Picture(t.to_string())),
            ["w", p, t] => Some(Event::Wrote(p.to_string(), t.to_string())),
            ["d"] => Some(Event::Done),
            ["r"] => Some(Event::Ready),
            ["s", t] => Some(Event::Source(t.to_string())),
            ["a"] => Some(Event::Waiting),
            ["k"] => Some(Event::WaitingKey),
            ["v"] => Some(Event::WaitingEvent),
            ["F", svg] => Some(Event::Frame((*svg).into())),
            ["b", n, line] => Some(Event::Bound(n.parse().ok()?, line.to_string())),
            _ => None,
        }
    }
}

/// The worker's files (trunk builds them beside the page, unhashed).
const WORKER: [&str; 2] = ["xetal-runner.js", "xetal-runner_bg.wasm"];

/// The build id the worker's URLs carry (build.rs), so a new page is
/// never run by a cached old worker.
const BUILD: &str = env!("XETAL_RUNNER_BUILD");

/// The worker's script as a blob URL: trunk's loader shim rewritten
/// with the page's address as the base and the build id on each file,
/// which is what makes the browser fetch this build's worker and not
/// the one it cached (the files' names never change).
pub(crate) fn worker_url() -> Option<String> {
    let base = web_sys::window()?.location().href().ok()?;
    let at = |file: &str| format!("new URL('{file}?v={BUILD}', '{base}').href");
    let script = format!(
        "importScripts({});wasm_bindgen({});",
        at(WORKER[0]),
        at(WORKER[1])
    );
    let parts = js_sys::Array::of1(&wasm_bindgen::JsValue::from_str(&script));
    let options = web_sys::BlobPropertyBag::new();
    options.set_type("text/javascript");
    let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options).ok()?;
    web_sys::Url::create_object_url_with_blob(&blob).ok()
}
