// The X_eTaL debugger in VS Code: the adapter is `xetal dap`, the
// binary named by the setting xetal.path (docs/debugging.md); and the
// array viewer, a panel drawn by the adapter's xetal/visualize request
// for a variable (its context menu) or an expression (the command).
const vscode = require("vscode");

function activate(context) {
  const factory = {
    createDebugAdapterDescriptor() {
      const xetal = vscode.workspace.getConfiguration("xetal").get("path") || "xetal";
      return new vscode.DebugAdapterExecutable(xetal, ["dap"]);
    },
  };
  context.subscriptions.push(
    vscode.debug.registerDebugAdapterDescriptorFactory("xetal", factory),
    vscode.commands.registerCommand("xetal.visualize", visualize)
  );
}

// From a variable's context menu `item` holds its variablesReference;
// from the command palette an expression is asked for.
async function visualize(item) {
  const session = vscode.debug.activeDebugSession;
  if (!session || session.type !== "xetal") {
    return vscode.window.showWarningMessage("Visualize needs a stopped X_eTaL debug session.");
  }
  const args = {};
  if (item && item.variable && item.variable.variablesReference) {
    args.variablesReference = item.variable.variablesReference;
  } else {
    const expression = await vscode.window.showInputBox({ prompt: "Expression to visualize" });
    if (!expression) return;
    args.expression = expression;
  }
  const kinds = ["grid", "grid (heat)", "slices", "cubes"];
  const kind = await vscode.window.showQuickPick(kinds, { placeHolder: "View" });
  if (!kind) return;
  args.view = kind.split(" ")[0];
  args.heat = kind !== "grid";
  try {
    const shown = await session.customRequest("xetal/visualize", args);
    show(args.expression || item.variable.name, shown);
  } catch (e) {
    vscode.window.showErrorMessage(String(e.message || e));
  }
}

// A panel with the SVG and the text under it; the SVG is inlined as an
// image (a data URL), so nothing in it runs.
function show(title, shown) {
  const panel = vscode.window.createWebviewPanel("xetalView", `X_eTaL: ${title}`, vscode.ViewColumn.Beside, {});
  const url = "data:image/svg+xml;base64," + Buffer.from(shown.svg).toString("base64");
  const text = shown.text.replace(/&/g, "&amp;").replace(/</g, "&lt;");
  panel.webview.html = `<!DOCTYPE html><html><body style="background:#fff;color:#111">
<img src="${url}" alt="the value drawn"/><pre>${text}</pre></body></html>`;
}

function deactivate() {}

module.exports = { activate, deactivate };
