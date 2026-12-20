# Completion: most-likely first, by the shape of the name

A design for a smarter completion in the REPL, `xetal edit`, the live
demo and outside editors (Emacs first). It extends the one engine all
of them already share, `xetal-complete`; it adds no syntax and changes
nothing in the language.

## 1. What there is now

`components/complete` (`xetal_complete::complete(text, cursor, ctx)`)
returns the candidates for the word at the cursor, sorted by label:

| Typed | Offered |
| ----- | ------- |
| `r_`, `ran` | built-ins (with their type), System macros, names the text binds with `:=` |
| `"x:" u_se< "St` | standard libraries, standard macro libraries, saved files |
| `x:` (an imported alias) | that library's `l:` and `m:` exports, with their `##` doc line |
| `_` inside a block | `_l`, `_r`, `_u` |
| `# lint: ` | lint levels and names |

Hosts:

- the live demo (`xetal-suggest`): a list after a 300 ms pause; Tab
  or Enter accepts, Up and Down choose, Escape closes;
- `xetal edit` (`xetal-edit/src/suggest.rs`): the same keys;
- the REPL (`xetal-line/src/tab.rs`): Tab writes the first candidate,
  Tab again cycles. It passes only the current line, no saved files and
  the standard libraries alone, so a function defined two inputs ago,
  or a library on `XETAL_PATH`, is never offered;
- Emacs (`docs/emacs/xetal-mode.el`): no completion yet;
- `xetal lsp` is planned (docs/editors-plan.md, steps 184 to 188), not
  built.

Three gaps follow. The first candidate is the alphabetically first,
not the likeliest. What the program cannot see yet (a library on the
path it does not import, a name it uses before defining it) is never
offered. And outside editors cannot reach the engine at all.

## 2. The idea

A name's shape says what it is, before any type checking: X_eTaL
decides grammatical class from the decoration alone (lang-choices,
rule 4). Completion can do the same. A prefix picks a *situation*.
Each situation has a few *sources*, cheap ones first. A *ranker*
puts the likeliest candidate first, so Tab (or Enter in a list) is
usually right the first time.

### 2.1 Situations, from the word at the cursor

| Shape typed | Situation | Sources, in tier order |
| ----------- | --------- | ---------------------- |
| `r_`, `ra`, `r` (no colon) | a bare name | built-ins and System macros (T0); the buffer's own names (T0); exports of libraries on the path not yet imported, offered as `alias:name` with an import (T2); words seen anywhere, hippie style (T3) |
| `[]`, `[]N` | a system function | the catalog's `[]` names (T0) |
| `u:`, `u:x_` | a user function | `u:` names bound in the buffer or the session (T0); `u:` names *used* but not yet bound, best at the start of a line where a definition is being written (T1) |
| `l`, `la`, `st` (a word that is a prefix of an alias) | an alias | aliases the buffer imports, as `la:` (T0); in a library file, `l:` and `h:` (T0); the recommended aliases of libraries on the path (T2) |
| `la:`, `la:f` | an export | that library's exports with their doc line (T0, as now) |
| `zz:` (an alias nothing imports) | an export, import missing | libraries on the path whose recommended alias is `zz`, or that export the rest typed, each with its import (T2) |
| inside `u_se< "` | a library name | the standard ones, then every library on the path, the buffer's directory first (T0, T2 for the path) |
| `_` in a block, `# lint:` | as now | as now |

T0 to T3 are the tiers of section 2.3. "The buffer" is the whole text
of the file being edited. In the REPL it is the session's accepted
inputs (the workspace) followed by the current line.

### 2.2 Candidates with a second edit

Today a candidate is a label, the text to insert and a detail. It
gains optional *further edits*, like LSP's `additionalTextEdits`:

```rust
pub struct Candidate {
    pub label: String,
    pub insert: String,
    pub detail: String,
    pub edits: Vec<Edit>,   // new: other places changed on accept
    pub kind: Kind,         // new: Builtin, Local, Session, Export, Path, Word, ...
}
pub struct Edit { pub at: usize, pub delete: usize, pub insert: String }
```

The one use now is the import. Accepting `st:m_ean` for a typed
`m_ea` when nothing imports Stats inserts `"st:" u_se< "Stats"`:

- in a file: after the last `u_se<` line, or else after the file's
  `##` header block (`##` then a blank line), or else as the first
  line. Never between a `##` block and the definition it documents;
- in the REPL: the import is shown on the list (`+ "st:" u_se<
  "Stats"`). On accept, it is sent to the session as an input of its
  own before the current line, and the history records it as typed.

The alias comes from the library's header, which by the style guide
names it (`## ... "s:" u_se< "Stats"` or a `## >>` example's import
line). If the header names none, the alias is the name's lowercase
initials. If either clashes with an alias the buffer already uses, a
digit is added (`s2:`). The list shows the alias, so the user sees it
before accepting.

### 2.3 Tiers: how much work, how soon

| Tier | Work | When |
| ---- | ---- | ---- |
| T0 | the catalog and the buffer: a scan of the text, no parsing beyond the lexer | on Tab, and for the list after the short pause |
| T1 | the buffer's uses (names referenced, not bound) | with T0; cheap, but only shown when T0 offers little |
| T2 | the library index: every `.xtl`/`.xtlm` on the search path, its exports, doc lines and recommended alias | after a longer pause, or on a second Tab when T0 found nothing new |
| T3 | words: every word in the buffer, other open buffers, the REPL history, ranked by nearness (dabbrev, `hippie-expand`'s last resort) | only when T0 to T2 found nothing |

The search path is the one `u_se<` uses, in its order: the file's
directory, `userlibs/`, `XETAL_PATH`, the standard libraries. It comes
from the loader, never re-implemented, so completion never offers a
library that `u_se<` would not find.

The index is built once in the background and kept in memory. An
entry is checked against its file's modification time and size when
the file is next consulted. It can be stored at
`$XDG_CACHE_HOME/xetal/complete-index.json`, so a new REPL does not
rescan. A library that fails to lex is skipped and noted in the index
(`xetal complete --index` lists it); it is never an error during
editing.

Any keystroke cancels work still pending for the previous prefix
(debounce). A burst of typing therefore never opens a list or waits
for T2.

### 2.4 Ranking: the likeliest first

The engine sorts by a score made of fixed parts, compared in order,
so the order is deterministic and testable:

1. **situation fit**: an exact prefix match before an underline-free
   match (`ran` matching `r_ange`);
2. **use**: how often the name occurs in this buffer and session,
   recent uses counting more (a per-session count; a per-user count
   file only if the user turns it on, `[complete] learn = true`);
3. **nearness**: bound above the cursor before below; in the same
   definition before elsewhere;
4. **kind**: local and session names, then imported exports, then
   built-ins, then System macros, then path exports needing an import,
   then T3 words;
5. **length**: shorter first;
6. **label**: alphabetical, last.

Two checks keep it sane:

- A candidate needing an import never ranks first while the buffer
  offers anything at T0 or T1. An import is a larger change and must
  be the user's choice.
- The one exact name already typed is never offered again (as now).

### 2.5 New names

"Suggest names that might be defined now" is kept deterministic: the
names the buffer *uses* but does not bind (`u:s_core` called on line
12, bound nowhere). At the start of a line, typing `u:` offers them
first, each with its uses (`used on lines 12, 30`). Accepting one
writes `u:s_core := `. The engine invents no names and calls no model.
Anything generative stays outside it, in the editor, where the user
chose it.

## 3. Stopping and slowing it

Completion must never be in the way. Three modes, per host, set in
`~/.config/xetal/config.toml` (`[complete] mode = "auto"`) and
changeable at once:

| Mode | Behavior |
| ---- | -------- |
| `auto` | the list opens by itself after the pause (T0 at 300 ms, T2 at 1 s) |
| `tab` | nothing opens by itself; Tab completes and cycles (the REPL's behavior now) |
| `off` | Tab inserts a tab or indents |

Keys, the same in the REPL, `xetal edit` and the live demo:

| Key | Effect |
| --- | ------ |
| Escape | close the list; it does not reopen for this word |
| Ctrl-G | close the list and cancel pending work. Pressed with no list open, steps the mode down for this session (auto, then tab) and says so on the status line; `)complete auto` in the REPL, or the setting, brings it back |
| Tab | accept, or cycle (the `tab` mode) |
| Up, Down | choose |
| Enter | accept when a list is open, else as now |
| typing on | refine the list; a key that cannot continue a name closes it |

Ctrl-E is not used: it is end-of-line in readline and Emacs, and the
REPL's line editor keeps those keys. Ctrl-G is the cancel key Emacs
users expect. The pauses are settings too (`pause_ms = 300`,
`index_pause_ms = 1000`). A slower machine or a slower typist can
lengthen them, and 0 keeps T2 for Tab only.

## 4. Outside editors: `xetal complete`

One command serves every outside editor, and later becomes the
completion handler of `xetal lsp` (the same engine, so the LSP step
reuses it rather than re-implementing it):

```
xetal complete --at OFFSET [--file PATH] [--json] < buffer
xetal complete --serve      # JSON lines on stdin/stdout, the index kept warm
xetal complete --index      # build or show the library index
```

`--file` gives the buffer's directory, for the search path. The
output lists each candidate's label, insert, detail, kind and edits.
`--serve` answers one request per line, so an editor pays the start-up
and the index once.

### Emacs

`xetal-mode` gains `xetal-completion-at-point`, on
`completion-at-point-functions`. It talks to a `xetal complete
--serve` process per project:

- `:annotation-function` shows the type or doc line; `:company-kind`
  maps the kind, so company and corfu draw icons;
- `:exit-function` applies the further edits (the `u_se<` line), in
  one undo group with the insertion;
- `xetal-try-expand` is offered for `hippie-expand-try-functions-list`,
  placed before the dabbrev functions, so `M-/` cycles X_eTaL's
  candidates first and falls back to dabbrev;
- auto-popup is the completion UI's (corfu's `corfu-auto`, company's
  idle delay), not ours. Ctrl-G already cancels it there.

An Espanso-style global text expander is not needed for this. The
auto mode gives the same feel inside the tools, with knowledge of the
buffer. Espanso stays available for the user's own snippets.

### VS Code and others

`editors/vscode` registers a `CompletionItemProvider` over `xetal
complete --serve`. Zed and the JetBrains IDEs wait for `xetal lsp`.

## 5. Non-functional requirements

- **Performance**: T0 under 5 ms on a 5000-line buffer; T2 from a
  warm index under 20 ms; a cold index of the standard libraries and
  one `XETAL_PATH` directory of 100 libraries under 500 ms, built off
  the input thread. Measured by a bench in the component, not claimed.
- **Reliability**: no panic on any buffer (the engine's tests include
  random buffers, as the lexer's and parser's property tests do); a bad library is skipped, never fatal; a
  dead `--serve` process is restarted by the editor glue.
- **Determinism**: the same buffer, cursor, index and settings give
  the same list. Learned counts are off by default, and a test fixes
  them when on.
- **Privacy**: local only. No network, no model; the count file, if
  turned on, stays in the user's state directory.
- **Discoverability**: the list's detail line says where a candidate
  comes from (`built-in`, `line 12`, `Stats (adds an import)`);
  `)complete` in the REPL shows the mode and the keys.
- **Maintainability**: the engine stays pure (the host supplies
  buffer, session, index); new parts are new modules, or a new crate
  `xetal-complete-index` for the path index, within the gates (5
  modules a crate, 5 functions a module).
- **Testability**: one golden per situation and tier (buffer, cursor
  and index in, ranked list out), plus key-handling tests in each host.

## 6. Steps

1. **rank-and-session**: the ranker (2.4). The REPL passes the session's
   inputs and history and the loader's search path; Tab takes the
   likeliest. Situations for `u:` and aliases.
2. **library-index**: the index crate, unimported exports with the
   import edit (2.2), recommended aliases, the `u_se<` string from the
   whole path.
3. **new-names-and-words**: names used but not bound (2.5); T3 words.
4. **modes-and-keys**: the three modes and the keys (section 3), the
   same in the REPL, `xetal edit` and the live demo; the settings.
5. **complete-command**: `xetal complete` and `--serve`, with golden
   transcripts.
6. **emacs-capf**: `xetal-completion-at-point`, `xetal-try-expand`,
   ERT tests in `docs/emacs/test/`; then the VS Code provider.

## 7. Open questions for the user

- Should the REPL default to `auto` (a list after a pause) or keep
  `tab`? Proposed: `tab` in the REPL, `auto` in `xetal edit` and the
  live demo.
- Should learned counts across sessions (2.4, use) be offered at all?
  Proposed: yes, off by default.
- Is Ctrl-G, stepping the mode down, enough? Or should a second key
  turn completion off at once? Proposed: Ctrl-G, then `)complete off`.
