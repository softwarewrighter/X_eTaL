# X_eTaL for VS Code

Debug X_eTaL programs: breakpoints (with conditions and hit counts),
the call stack, variables (an array a page at a time), watches, and
stepping back in time (Step Back, Reverse Continue in the debug
toolbar). The adapter is `xetal dap`; see
[docs/debugging.md](../../docs/debugging.md).

## Install from this folder

```bash
cd editors/vscode
npx @vscode/vsce package        # makes xetal-0.1.0.vsix
code --install-extension xetal-0.1.0.vsix
```

`xetal` must be on the PATH, or set `xetal.path` in the settings.
Open an `.xtl` file, then Run > Start Debugging (F5).

## The array viewer

While stopped, right-click an array in Variables and choose **X_eTaL:
Visualize Array** (or run the command and type an expression), then a
view: a grid (paged through a window, optionally colored by
magnitude), a rank-3 value's slices, or its block of cubes. The panel
shows the drawing and its text.
