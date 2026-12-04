"""The Rosetta stone's data, demos/rosetta/data.xtln, for the scripts
that check and render it: read through X_eTaL's own `.xtln` reader
(`xetal data --json`) and written through its canonical writer
(`[]X_PUT`), so the scripts hold no reader or writer of their own.
Both need the debug build (`target/debug/xetal`)."""

import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "demos/rosetta/data.xtln"
XETAL = ROOT / "target/debug/xetal"


def load():
    """The data as JSON: the lists as lists of strings, the tables as
    objects of objects of strings."""
    r = subprocess.run([str(XETAL), "data", "--json", str(DATA)], capture_output=True, text=True)
    if r.returncode != 0:
        sys.exit(f"{DATA.relative_to(ROOT)}: {r.stderr.strip() or 'xetal data failed'} (build: just build-debug)")
    return json.loads(r.stdout)


def literal(text):
    """A text as an X_eTaL string literal."""
    escaped = text.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n").replace("\t", "\\t")
    return f'"{escaped}"'


def table(rows):
    """An object of objects of texts (a table keyed row then column) as
    X_eTaL source; a one-field object is its pair (XN7), and an empty
    row is left out."""
    def obj(fields):
        parts = [f"({literal(k)}, {v})" for k, v in fields]
        return parts[0] if len(parts) == 1 else "(" + ", ".join(parts) + ")"
    return obj([(r, obj([(c, literal(v)) for c, v in cols.items()])) for r, cols in rows.items() if cols])


def put_table(name, rows):
    """Write the table `name` into the data file by []X_PUT: the entry
    replaced in the canonical form, the rest of the file (doc lines
    included) kept."""
    program = f"_ := {literal(str(DATA))} []X_PUT ({literal(name)}, {table(rows)})\n"
    with tempfile.NamedTemporaryFile("w", suffix=".xtl", delete=False) as f:
        f.write(program)
    r = subprocess.run([str(XETAL), "run", f.name], capture_output=True, text=True)
    Path(f.name).unlink()
    if r.returncode != 0:
        sys.exit(f"{DATA.relative_to(ROOT)}: writing {name}: {r.stderr.strip()}")
