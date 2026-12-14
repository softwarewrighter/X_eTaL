Files of bytes (T12, D250; RX1 landed): []B_GET, []B_GETR (path,
offset, length) seeking on disk with error[past-end], []B_SIZE,
[]B_PUT; names confirmed with the user 2026-12-13 (whole, range,
size). Store get_bytes takes an optional range and returns a Part; new
crate xetal-binary keeps non-UTF-8 bytes in text stores as marked hex
(live demo). Four new goldens, two spec rejections, reference entries.
Checks: fmt, build, clippy, tests for base, eval, system, cli, web,
debug, debugtui; spec corpus; sw-checklist 474/0; locks; spelling.
