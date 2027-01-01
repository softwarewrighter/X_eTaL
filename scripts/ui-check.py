#!/usr/bin/env -S uv run --no-project --with playwright python
"""Deep UI tests of the live demos (docs/ui-nightly.md): a headless
Chromium (Playwright) opens each published site in
scripts/ui-scenarios.toml, types each scenario into the ASCII pane and
checks the Rendered, Types and output panes, exercises the chrome
(Help, Open, Save, Zoom, Tab, Lint, completion, the
Terminal page), and compares the
footer's build stamp with the repository's main. A failure leaves a
screenshot under work/ui/.

    scripts/ui-check.py                 # every site, every scenario
    scripts/ui-check.py --site X_eTaL   # sites whose name contains this
    scripts/ui-check.py --list          # the sites and scenarios, no browser
    scripts/ui-check.py --check         # the data file is well formed

The browser is Playwright's Chromium, or the one UI_BROWSER names (an
installed /usr/bin/chromium). The exit status is the number of
failures. Python 3.11+ (tomllib); uv supplies playwright.
"""

import argparse
import re
import subprocess
import sys
import time
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "scripts" / "ui-scenarios.toml"
SHOTS = ROOT / "work" / "ui"
SOURCE = 'textarea[aria-label="source, as typed"]'
RENDERED = "section.rendered pre"
OUTPUT = "section.output pre"
TITLE = "section.output h2"
STAMP = re.compile(r"Build \((\S+) ([0-9a-f]{7,40}) (\S+)\)")
PAUSE = 0.6


def load():
    """The sites and scenarios, checked for the fields the runs need."""
    data = tomllib.loads(DATA.read_text())
    for site in data.get("site", []):
        for key in ("name", "url", "repo", "stamp"):
            assert key in site, f"site without {key}: {site}"
        assert site["stamp"] in ("main", "report", "none"), site["name"]
    for s in data.get("scenario", []):
        assert "name" in s and "source" in s, f"scenario without name or source: {s}"
        assert not s.get("output") or s.get("run"), f"{s['name']}: output needs run = true"
    return data


def main_sha(repo):
    """The commit at the head of `repo`'s main, from GitHub."""
    out = subprocess.run(
        ["git", "ls-remote", f"https://github.com/{repo}.git", "refs/heads/main"],
        capture_output=True, text=True, timeout=60, check=False,
    ).stdout
    return out.split()[0] if out.split() else ""


class Run:
    """One site's checks: the page, the failures, the screenshots."""

    def __init__(self, page, site, quiet):
        self.page, self.site, self.quiet, self.failures = page, site, quiet, 0

    def fail(self, what):
        self.failures += 1
        SHOTS.mkdir(parents=True, exist_ok=True)
        slug = re.sub(r"[^A-Za-z0-9]+", "-", f"{self.site['name']}-{what}")[:80]
        shot = SHOTS / f"{time.strftime('%Y-%m-%d')}-{slug}.png"
        try:
            self.page.screenshot(path=str(shot))
        except Exception:  # noqa: BLE001 - a page gone is the failure already reported
            shot = "(no screenshot)"
        print(f"  FAIL {self.site['name']}: {what} [{shot}]")

    def ok(self, what):
        if not self.quiet:
            print(f"  ok   {what}")

    def expect(self, what, text, parts):
        missing = [p for p in parts if p not in text]
        if missing:
            self.fail(f"{what}: missing {missing!r} in {text[:300]!r}")
        else:
            self.ok(what)

    def type_source(self, source):
        self.page.fill(SOURCE, source)
        time.sleep(PAUSE)

    def scenario(self, s):
        self.type_source(s["source"])
        if s.get("rendered"):
            self.expect(f"{s['name']}: rendered", self.page.inner_text(RENDERED), s["rendered"])
        if s.get("types"):
            self.expect(f"{s['name']}: types", self.page.inner_text(OUTPUT), s["types"])
        if s.get("run"):
            button = s.get("button", "Run")
            self.page.click(f"button:text-is('{button}')")
            self.wait_run("Notebook" if button == "Notebook" else "Output")
            self.expect(f"{s['name']}: output", self.page.inner_text(OUTPUT), s.get("output", []))

    def wait_run(self, title="Output"):
        """Until the run has ended: the spinner (`running`) is gone and
        the output pane has its title (Output, or Notebook)."""
        try:
            self.page.wait_for_selector("main.panes.running", timeout=3000)
        except Exception:  # noqa: BLE001 - a short run has ended already
            pass
        self.page.wait_for_selector("main.panes:not(.running)", timeout=60000)
        self.wait_title(title)

    def wait_title(self, text, seconds=20):
        for _ in range(int(seconds / 0.2)):
            if self.page.inner_text(TITLE).strip(" \u25b6").startswith(text):
                return True
            time.sleep(0.2)
        self.fail(f"the output pane never read {text!r}: {self.page.inner_text(TITLE)!r}")
        return False

    def stamp(self):
        """The footer's build commit against the repository's main."""
        if self.site["stamp"] == "none":
            return None
        text = self.page.inner_text("footer")
        m = STAMP.search(text)
        if not m:
            return self.fail(f"no build stamp in the footer: {text!r}")
        head = main_sha(self.site["repo"])
        same = head.startswith(m.group(2))
        if self.site["stamp"] == "main" and not same:
            self.fail(f"the site is built from {m.group(2)}, main is {head[:12]}")
        else:
            self.ok(f"build stamp {m.group(2)} ({'main' if same else 'not main, as pinned'})")

    def check_help(self):
        self.page.click("button:text-is('Help')")
        dialog = self.page.locator("[role=dialog][aria-label=Help]")
        if dialog.count() == 0 or "Editing" not in dialog.inner_text():
            return self.fail("Help did not open with its Editing section")
        self.page.keyboard.press("Escape")
        time.sleep(0.3)
        self.expect("help: closed by Escape", str(dialog.count()), ["0"])

    def check_repos(self):
        """The footer's Repositories button opens the dialog of every
        X_eTaL repository (repos.tsv): each row with its code and its
        live demos; Escape closes it."""
        self.page.click("footer button.link:text-is('Repositories')")
        dialog = self.page.locator("#repos:popover-open")
        if dialog.count() == 0:
            return self.fail("Repositories did not open its dialog")
        rows = self.page.locator("#repos tr:not(.group)").count()
        self.expect("repos: every repository listed", str(rows >= 19), ["True"])
        first = self.page.locator("#repos tr:not(.group) a").first.get_attribute("href")
        self.expect("repos: the language first", first, ["github.com/softwarewrighter/X_eTaL"])
        self.page.keyboard.press("Escape")
        time.sleep(0.3)
        self.expect("repos: closed by Escape", str(dialog.count()), ["0"])

    def check_open(self):
        self.page.click("button.open")
        self.page.click(".menu .group-header:has-text('Demos')")
        item = self.page.locator(".menu .item:has-text('life.xtl')").first
        if item.count() == 0:
            return self.fail("Open lists no life.xtl under Demos")
        item.click()
        time.sleep(PAUSE)
        self.expect("open: life.xtl loaded", self.page.input_value(SOURCE), ["Life"])

    def check_save(self):
        self.type_source("saved := 42\nsaved")
        self.page.once("dialog", lambda d: d.accept("ui-test.xtl"))
        self.page.click("button:text-is('Save as')")
        time.sleep(PAUSE)
        self.page.reload()
        self.page.wait_for_selector(SOURCE)
        self.page.click("button.open")
        self.page.click(".menu .group-header:has-text('Your files')")
        item = self.page.locator(".menu .item:has-text('ui-test.xtl')").first
        if item.count() == 0:
            return self.fail("Save as: ui-test.xtl is not among Your files after a reload")
        item.click()
        time.sleep(PAUSE)
        self.expect("save: the file reloads from local storage", self.page.input_value(SOURCE), ["saved := 42"])

    def check_zoom(self):
        self.page.focus(SOURCE)
        self.page.keyboard.press("Control+.")
        time.sleep(0.3)
        zoomed = self.page.locator("main.panes.zoomed").count()
        self.page.keyboard.press("Control+.")
        self.expect("zoom: Ctrl-. zooms the pane", str(zoomed), ["1"])

    def check_focus(self):
        self.page.focus(SOURCE)
        self.page.keyboard.press("Tab")
        time.sleep(0.3)
        current = self.page.locator("section.pane.current").get_attribute("class") or ""
        self.expect("focus: Tab moves to the Rendered pane", current, ["rendered"])

    def check_lint(self):
        self.type_source("u:k_eep := { a b -> a }\n1 u:k_eep 2")
        self.page.wait_for_selector("main.panes:not(.running)")
        self.page.click("button:text-is('Lint')")
        self.wait_title("Lint")
        self.expect("lint: the finding", self.page.inner_text(OUTPUT), ["warning[unused-binding]", "1 warning(s)"])
        self.page.click("button:text-is('Fix 1')")
        time.sleep(PAUSE)
        self.expect("lint: Fix rewrites the parameter", self.page.input_value(SOURCE), ["{ a _u -> a }"])

    def check_complete(self):
        # r_ang, not r_an: r_ank fits r_an too and, being shorter, is
        # offered first (D259).
        self.type_source("1 + r_an")
        self.page.keyboard.press("End")
        self.page.type(SOURCE, "g")
        time.sleep(1.0)
        rows = self.page.locator("ul.suggest li")
        if rows.count() == 0:
            return self.fail("complete: no list after typing r_ang")
        self.expect("complete: r_ange offered", rows.first.inner_text(), ["r_ange"])
        self.page.keyboard.press("Tab")
        time.sleep(0.3)
        self.expect("complete: Tab writes it", self.page.input_value(SOURCE), ["1 + r_ange"])
        self.page.type(SOURCE, " + r_a")
        time.sleep(1.0)
        self.page.keyboard.press("Escape")
        self.page.type(SOURCE, "n")
        time.sleep(1.0)
        if self.page.locator("ul.suggest li").count() != 0:
            return self.fail("complete: Escape closes the list for the word")
        self.page.keyboard.press("Control+g")
        time.sleep(0.3)
        self.expect("complete: Ctrl-G steps down to tab", self.page.inner_text(".suggest-notice"), ["completion: tab"])

    def check_terminal(self):
        """The Terminal button opens a shell on the file in xetal edit;
        the editor's screen after the same keys is the one `xetal edit
        --screen` prints (reg/edit-screen-run.out); the shell runs a
        command; exit brings the file back to the three panes."""
        self.type_source("")
        self.page.click("button:text-is('Terminal')")
        self.page.wait_for_selector("pre.tui")
        self.page.focus("pre.tui")
        self.page.keyboard.press("Control+q")
        self.page.keyboard.press("Control+q")
        self.page.keyboard.type("xetal edit screen-sum.xtl")
        self.page.keyboard.press("Enter")
        self.page.keyboard.type("1 + 2")
        self.page.keyboard.press("Control+r")
        time.sleep(0.5)
        self.same_screen("terminal: the editor's screen is xetal edit --screen's", "edit-screen-run")
        self.page.keyboard.press("Control+q")
        self.page.keyboard.press("Control+q")
        self.page.keyboard.type("xetal eval -e '6 * 7'")
        self.page.keyboard.press("Enter")
        time.sleep(0.3)
        self.expect("terminal: the shell runs xetal eval", self.page.inner_text("pre.tui"), ["$ xetal eval -e '6 * 7'", "42"])
        self.page.keyboard.type("exit")
        self.page.keyboard.press("Enter")
        self.page.wait_for_selector(SOURCE)
        self.expect("terminal: exit brings the file back", self.page.input_value(SOURCE), ["1 + 2"])

    def check_debug(self):
        """The Debug button opens the debugger page on the file: a click
        in the margin sets a breakpoint, F5 runs to it, a variable reads
        its value, a watch is typed, the viewer draws an array, Shift-F5
        steps back, and Leave returns to the editor with the file."""
        self.type_source("a := 1 + 2\nm := 2 3 r_eshape r_ange 6\nb := a * 2\na + b")
        self.page.click("button:text-is('Debug')")
        self.page.wait_for_selector(".xetal-debugger")
        self.page.click(".dbg-line:nth-child(3) .dbg-margin")
        self.page.focus(".xetal-debugger")
        self.page.keyboard.press("F5")
        time.sleep(0.3)
        self.expect("debug: F5 stops at the breakpoint", self.page.inner_text(".dbg-source h2"), ["breakpoint at line 3"])
        self.expect("debug: the variables", self.page.inner_text(".dbg-side"), ["a = 3", "m = Int 2 3"])
        self.page.fill(".dbg-list input", "a * 10")
        self.page.press(".dbg-list input", "Enter")
        time.sleep(0.2)
        self.expect("debug: a watch", self.page.inner_text(".dbg-side"), ["a * 10 = 30"])
        self.page.click(".dbg-viewer button:text-is('Grid')")
        self.page.wait_for_selector("img.dbg-view")
        self.ok("debug: the viewer draws the array")
        self.page.focus(".xetal-debugger")
        self.page.keyboard.press("Shift+F5")
        time.sleep(0.3)
        self.expect("debug: Shift-F5 steps back", self.page.inner_text(".dbg-source h2"), ["line 2"])
        self.page.click("button:text-is('Leave')")
        self.page.wait_for_selector(SOURCE)
        self.expect("debug: Leave brings the file back", self.page.input_value(SOURCE), ["b := a * 2"])
        self.check_debug_panes()

    def check_debug_panes(self):
        """The debugger's source is rendered (decorated, colored by token)
        with As written a tab away; its output pane scrolls inside the
        page and keeps the newest line in view; the editor's dividers
        resize its panes."""
        self.type_source("n! := 0\n" + "n! := n! + 1\nn!\n" * 30)
        self.page.click("button:text-is('Debug')")
        self.page.wait_for_selector(".xetal-debugger")
        self.expect("debug: the source is rendered", self.page.inner_text(".dbg-code"), ["\u2190"])
        if self.page.locator(".dbg-code span.c-number").count() == 0:
            self.fail("debug: the rendered source is not colored by token")
        else:
            self.ok("debug: the rendered source is colored by token")
        self.page.click(".dbg-tab:text-is('As written')")
        self.expect("debug: As written shows the source as typed", self.page.inner_text(".dbg-code"), [":="])
        self.page.focus(".xetal-debugger")
        self.page.keyboard.press("F5")
        time.sleep(0.5)
        self.expect("debug: the output", self.page.inner_text(".dbg-output"), ["30"])
        fits = self.page.evaluate("""() => {
            const o = document.querySelector('.dbg-output'), b = o.getBoundingClientRect();
            return b.bottom <= window.innerHeight + 1 && o.scrollTop + o.clientHeight >= o.scrollHeight - 2;
        }""")
        self.expect("debug: the output pane is on screen, scrolled to its end", str(fits), ["True"])
        before = self.page.evaluate("document.querySelector('.dbg-source').getBoundingClientRect().width")
        bar = self.page.locator(".dbg-panes > .divider.columns").bounding_box()
        y = bar["y"] + bar["height"] / 2
        self.page.mouse.move(bar["x"] + 4, y)
        self.page.mouse.down()
        self.page.mouse.move(bar["x"] - 150, y, steps=5)
        self.page.mouse.up()
        after = self.page.evaluate("document.querySelector('.dbg-source').getBoundingClientRect().width")
        if after < before - 100:
            self.ok("debug: a drag of the divider narrows the source")
        else:
            self.fail(f"debug: the divider drag left the source {before} -> {after} wide")
        self.page.dblclick(".dbg-panes > .divider.columns")
        self.check_debug_tools()
        self.page.click("button:text-is('Leave')")
        self.page.wait_for_selector(SOURCE)

    def check_debug_tools(self):
        """On the debugger page (the program above run to its end): the
        buttons show their keys; Clear (Shift-L) empties the output;
        Restart (Shift-R) starts again from the first statement; Source
        takes a program typed in, or a file uploaded, and debugs it."""
        self.expect("debug: the buttons show their keys", self.page.inner_text(".dbg-controls"), ["F5", "F10", "F11"])
        self.page.click(".dbg-clear")
        self.expect("debug: Clear empties the output", repr(self.page.inner_text(".dbg-output").strip()), ["''"])
        self.page.focus(".xetal-debugger")
        self.page.keyboard.press("Shift+R")
        time.sleep(0.3)
        self.expect("debug: Restart stops before the first statement", self.page.inner_text(".dbg-source h2"), ["line 1"])
        self.page.click("button:text-is('Source\u2026')")
        box = 'textarea[aria-label="program to debug, as typed"]'
        self.page.fill(box, "x := 6 * 7\nx")
        self.page.click(".dbg-sourcebox button:text-is('Debug')")
        self.expect("debug: Source debugs the program typed in", self.page.inner_text(".dbg-code"), ["x \u2190 6 \u00d7 7"])
        self.page.focus(".xetal-debugger")
        self.page.keyboard.press("F5")
        time.sleep(0.3)
        self.expect("debug: and runs it", self.page.inner_text(".dbg-output"), ["42"])
        self.page.click("button:text-is('Source\u2026')")
        upload = {"name": "up.xtl", "mimeType": "text/plain", "buffer": b"y := 2 + 3\ny * 10\n"}
        self.page.set_input_files(".dbg-sourcebox input[type=file]", files=[upload])
        self.page.wait_for_function("document.querySelector('.dbg-sourcebox textarea').value.includes('y * 10')")
        self.page.click(".dbg-sourcebox button:text-is('Debug')")
        self.expect("debug: Source debugs an uploaded file under its name", self.page.inner_text(".dbg-source h2"), ["up.xtl"])

    def check_explore(self):
        """The Explore button opens Explore mode on the file: every part
        has its value, a value row selects its expression, a hover over
        the rendered text shows the part there, the text runs again a
        moment after typing stops, an error keeps the last good values,
        Tree draws the tree (a click on a node selects it), and Leave
        returns to the editor with the file."""
        self.type_source("v := 1 2 3\n'+ r_/ v * 2")
        self.page.click("button:text-is('Explore')")
        self.page.wait_for_selector(".xetal-explorer")
        values = ".ex-values"
        self.expect("explore: the values", self.page.inner_text(values), ["2 4 6", "12"])
        self.page.click(".ex-row:has(td.ex-val:has-text('2 4 6'))")
        self.expect("explore: a value selects its expression", self.page.inner_text(".ex-focus"), ["2 4 6"])
        if self.page.locator(".ex-rendered .ex-sel").count() == 0:
            self.fail("explore: the selected expression is not marked in the rendered text")
        else:
            self.ok("explore: the selected expression is marked")
        box = 'textarea[aria-label="expression, as typed"]'
        self.page.fill(box, "1 + 2 * 3")
        time.sleep(0.8)
        self.expect("explore: runs again after typing", self.page.inner_text(values), ["7", "6"])
        self.page.hover(".ex-rendered span:text-is('\u00d7')")  # `*` as rendered
        self.expect("explore: a hover shows the part there", self.page.inner_text(".ex-focus"), ["6"])
        self.page.fill(box, "1 +")
        time.sleep(0.8)
        self.expect("explore: an error beside the last good values", self.page.inner_text(".xetal-explorer"), ["without an error", "7"])
        self.page.fill(box, "1 + 2 * 3")
        time.sleep(0.8)
        self.page.click("button:text-is('Tree')")
        self.page.wait_for_selector(".ex-tree svg")
        self.page.click(".ex-tree g.node:has(text:text-is('+'))")
        self.expect("explore: a click on a node selects it", self.page.inner_text(".ex-focus"), ["7"])
        self.page.click("button:text-is('Leave')")
        self.page.wait_for_selector(SOURCE)
        self.expect("explore: Leave brings the file back", self.page.input_value(SOURCE), ["v := 1 2 3"])

    def same_screen(self, what, golden):
        """The page's terminal rows against a golden's screen, line by
        line, trailing blanks ignored."""
        want = (ROOT / "reg" / f"{golden}.out").read_text().rstrip("\n").split("\n")
        rows = self.page.locator("pre.tui .row")
        got = [rows.nth(i).inner_text().rstrip() for i in range(rows.count())]
        diff = [i for i, (a, b) in enumerate(zip(got, want)) if a != b.rstrip()]
        if len(got) != len(want) or diff:
            at = diff[0] if diff else min(len(got), len(want))
            self.fail(f"{what}: row {at + 1} differs: {got[at:at + 1]!r} vs {want[at:at + 1]!r}")
        else:
            self.ok(what)

    def check_libdev(self):
        """The Library button opens the library development view: five
        panes (the library and the program, each typed and rendered, and
        the types) and two dividers; the program's types read with no
        error (the library is in the store); Run in the Program pane shows
        its output (boxed with Boxed); a bad name is marked; each kind
        keeps its own draft (functions start as Means.xtl, which checks;
        macros come back as Twice.xtlm); a drag moves the column split,
        and Leave returns to the editor. A saved Twice.xtl holding macros
        (what the page before saved on a switch of kind) is named, with
        a button that removes it, after which the program checks."""
        self.page.evaluate("localStorage.setItem('xetal:Twice.xtl', 'm:t_wice< := { @ b -> b }')")
        self.page.click("button:text-is('Library')")
        self.page.wait_for_selector(".xetal-libdev")
        self.page.wait_for_selector(".libdev-stray")
        self.expect("libdev: a stray twin is named", self.page.inner_text(".libdev-stray"), ["Twice.xtl is saved too"])
        self.page.click(".libdev-stray button.remove")
        self.page.wait_for_selector(".libdev-stray", state="detached")
        self.ok("libdev: Remove deletes the stray twin")
        panes = self.page.locator(".libdev-panes > .pane").count()
        dividers = self.page.locator(".libdev-panes > .divider").count()
        self.expect("libdev: five panes, two dividers", f"{panes} {dividers}", ["5 2"])
        self.expect("libdev: the library's pane", self.page.inner_text(".libdev-panes .library h2"), ["Twice.xtlm"])
        self.expect("libdev: the library rendered", self.page.inner_text(".libdev-panes .library-drawn pre"), ["wice<"])
        types = self.page.inner_text(".libdev-panes .output pre")
        if "error" in types:
            self.fail(f"libdev: the program's types: {types!r}")
        else:
            self.ok("libdev: the program checks against the library")
        self.page.click(".libdev-panes .program h2 button.run")
        self.expect("libdev: Run shows the output", self.page.inner_text(".libdev-panes .output pre"), ["100"])
        self.page.check(".libdev-panes .program h2 .libdev-boxes input")
        self.page.click(".libdev-panes .program h2 button.run")
        self.expect("libdev: Boxed draws it boxed", self.page.inner_text(".libdev-panes .output pre"), ["100"])
        self.page.fill(".libdev-name", "twice")
        self.page.wait_for_selector(".libdev-name.bad")
        self.ok("libdev: a lowercase name is marked")
        self.page.fill(".libdev-name", "Twice")
        self.page.select_option(".libdev-kind", "xtl")
        self.expect("libdev: functions have their own draft", self.page.inner_text(".libdev-panes .library h2"), ["Means.xtl"])
        types = self.page.inner_text(".libdev-panes .output pre")
        if "error" in types:
            self.fail(f"libdev: the functions draft's types: {types!r}")
        else:
            self.ok("libdev: the functions draft checks")
        self.page.select_option(".libdev-kind", "xtlm")
        self.expect("libdev: macros come back", self.page.inner_text(".libdev-panes .library h2"), ["Twice.xtlm"])
        bar = self.page.locator(".libdev-panes > .divider.columns").bounding_box()
        y = bar["y"] + bar["height"] / 2
        self.page.mouse.move(bar["x"] + 4, y)
        self.page.mouse.down()
        self.page.mouse.move(bar["x"] - 120, y, steps=5)
        self.page.mouse.up()
        style = self.page.get_attribute(".libdev-panes", "style") or ""
        if "--source: 50%" in style:
            self.fail(f"libdev: the drag left the split at {style!r}")
        else:
            self.ok("libdev: a drag moves the column split")
        self.page.dblclick(".libdev-panes > .divider.columns")
        self.page.click("button:text-is('Leave')")
        self.page.wait_for_selector(SOURCE)
        self.ok("libdev: Leave returns to the editor")

    def check_collection(self):
        """X_eTaL-libraries in the live demo: Open lists the collection's
        demos; the Equations integrals demo loads, its e:e_q< call is
        typeset (KaTeX) in the Rendered pane, and it runs."""
        self.page.click("button.open")
        self.page.click(".menu .group-header:has-text('X_eTaL-libraries demos')")
        item = self.page.locator(".menu .item:has-text('Equations/integrals.xtl')").first
        if item.count() == 0:
            return self.fail("Open lists no Equations/integrals.xtl under X_eTaL-libraries demos")
        item.click()
        time.sleep(PAUSE * 2)
        math = self.page.locator(f"{RENDERED} .c-notation .katex").count()
        self.expect("collection: the integral is typeset", str(math > 0), ["True"])
        self.page.click("button:text-is('Run')")
        self.wait_run()
        self.expect("collection: Equations runs", self.page.inner_text(OUTPUT), ["0.8413", "1.9545"])

    def all(self, scenarios):
        self.page.goto(self.site["url"], wait_until="networkidle")
        self.stamp()
        if self.site.get("editor", True) is False:
            return
        self.page.wait_for_selector(SOURCE, timeout=30000)
        for s in scenarios:
            self.scenario(s)
        for name in self.site.get("checks", []):
            getattr(self, f"check_{name}")()


def run(args, data):
    from playwright.sync_api import sync_playwright

    import os
    failures = 0
    with sync_playwright() as p:
        browser_path = os.environ.get("UI_BROWSER")
        browser = p.chromium.launch(executable_path=browser_path) if browser_path else p.chromium.launch()
        for site in data["site"]:
            if args.site and args.site.lower() not in site["name"].lower():
                continue
            print(f"{site['name']} ({site['url']})")
            context = browser.new_context(viewport={"width": 1400, "height": 900})
            page = context.new_page()
            page.set_default_timeout(20000)
            r = Run(page, site, args.quiet)
            try:
                r.all(data["scenario"])
            except Exception as e:  # noqa: BLE001 - any error is this site's failure
                r.fail(f"{type(e).__name__}: {str(e)[:300]}")
            failures += r.failures
            context.close()
        browser.close()
    return failures


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--site", help="only sites whose name contains this")
    ap.add_argument("--list", action="store_true", help="print the sites and scenarios; no browser")
    ap.add_argument("--check", action="store_true", help="only check the data file")
    ap.add_argument("--quiet", action="store_true", help="only failures and the summary")
    args = ap.parse_args()
    data = load()
    if args.check:
        print(f"ui-check: {len(data['site'])} site(s), {len(data['scenario'])} scenario(s), data ok")
        return 0
    if args.list:
        for site in data["site"]:
            print(f"site: {site['name']}  {site['url']}  stamp={site['stamp']}  checks={site.get('checks', [])}")
        for s in data["scenario"]:
            print(f"scenario: {s['name']}" + ("  (run)" if s.get("run") else ""))
        return 0
    failures = run(args, data)
    print(f"ui-check: {failures} failure(s)")
    return failures


if __name__ == "__main__":
    sys.exit(main())
