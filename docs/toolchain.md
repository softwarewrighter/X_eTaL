# The Rust toolchain

X_eTaL is built and checked with one Rust version, named in
`rust-toolchain.toml` at the repository's root. rustup reads that
file in every directory below it, so `cargo` in any component uses
that version whatever your default is, and every machine and agent
sees the same warnings. The file also asks for `rustfmt`, `clippy`
and the `wasm32-unknown-unknown` target (the live demo). Once, in a
new clone, install it (with no name, rustup installs the version the
file gives, with its components and target):

```bash
rustup toolchain install
```

Without that, rustup still installs it the first time `cargo` runs,
but warns that this automatic install is deprecated.

Without the file, a newer `cargo` on one machine can report warnings
that an older one elsewhere never shows (Rust 1.97 added the unused
dependency warnings that way).

## Checking for warnings

Before any commit or push, a build and clippy with no warning at all
(CLAUDE.md):

```bash
just warnings              # every component, and the web build for wasm32
just warnings eval cli     # only these components
```

It prints each warning with its component and fails if there is one.
A warning is fixed, never silenced with `#[allow]`.

## After `rustup update`

`rustup update` installs a newer stable, but this repository keeps
building with the pinned version until the file moves. To move it:

```bash
rustup update
just toolchain-bump            # to the stable rustup just installed
just toolchain-bump 1.101.0    # or to a version you name
```

`toolchain-bump` writes the new version into `rust-toolchain.toml`,
installs it with the components and target, and runs `just warnings`.

- If it reports no warnings, commit `rust-toolchain.toml` alone, with
  a `build` line in `CHANGES.md` naming the old and new versions.
- If the new Rust brings warnings, fix them before anything else and
  commit the fixes together with `rust-toolchain.toml`, so no commit
  ever builds with warnings. Run the tests of the components you
  changed.

Do this when convenient, not mid-step: a new Rust changes no X_eTaL
behavior, only what the compiler and clippy say.

## Checking which Rust is in use

```bash
rustup show active-toolchain   # the version this directory uses, and why
rustc --version
```
