const fs = require("fs");
const os = require("os");
const path = require("path");
const vscode = require("vscode");

const THEME = "icedcn dark";
const FONT = "Geist";
const FILES = ["Geist-Variable.ttf", "Geist-Italic-Variable.ttf"];
const SETTING = "custom-ui-style.font.sansSerif";
const DECLINED = "geist.declined";

function activate(context) {
  const apply = () => {
    if (vscode.workspace.getConfiguration("workbench").get("colorTheme") === THEME) {
      setup(context).catch((error) => console.error("icedcn:", error));
    }
  };
  apply();
  context.subscriptions.push(
    vscode.workspace.onDidChangeConfiguration((event) => {
      if (event.affectsConfiguration("workbench.colorTheme")) apply();
    }),
  );
}

async function setup(context) {
  installFonts(context);
  if (vscode.workspace.getConfiguration().get(SETTING) || context.globalState.get(DECLINED)) {
    return;
  }
  const choice = await vscode.window.showInformationMessage(
    "Use Geist for the VS Code interface, like the icedcn browser?",
    "Use Geist",
    "Not now",
  );
  if (choice === "Use Geist") {
    await vscode.workspace
      .getConfiguration()
      .update(SETTING, FONT, vscode.ConfigurationTarget.Global);
  } else if (choice === "Not now") {
    await context.globalState.update(DECLINED, true);
  }
}

// Windows only registers fonts through its installer, so it opens the files instead.
function installFonts(context) {
  const dir = {
    darwin: path.join(os.homedir(), "Library", "Fonts"),
    linux: path.join(os.homedir(), ".local", "share", "fonts"),
  }[process.platform];
  const source = (file) => path.join(context.extensionPath, "fonts", file);
  if (!dir) {
    if (!context.globalState.get("geist.opened")) {
      FILES.forEach((file) => vscode.env.openExternal(vscode.Uri.file(source(file))));
      context.globalState.update("geist.opened", true);
    }
    return;
  }
  fs.mkdirSync(dir, { recursive: true });
  const installed = fs.readdirSync(dir).filter((file) => /^Geist[-_[]/i.test(file));
  const upright = installed.some((file) => !/italic/i.test(file));
  const italic = installed.some((file) => /italic/i.test(file));
  for (const file of FILES) {
    if (/italic/i.test(file) ? italic : upright) continue;
    fs.copyFileSync(source(file), path.join(dir, file));
  }
}

module.exports = { activate };
