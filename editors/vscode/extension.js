const fs = require("fs");
const os = require("os");
const path = require("path");
const vscode = require("vscode");

const FONT = "Geist";
const FILES = ["Geist-Variable.ttf", "Geist-Italic-Variable.ttf"];
const CUSTOM_UI_STYLE = "subframe7536.custom-ui-style";
const SETTING = "custom-ui-style.font.sansSerif";

function activate(context) {
  context.subscriptions.push(
    vscode.commands.registerCommand("icedcn.installGeist", () => installGeist(context)),
    vscode.commands.registerCommand("icedcn.useGeist", useGeist),
  );
}

// Windows only registers fonts through its installer, so it opens the files instead.
async function installGeist(context) {
  const dir = {
    darwin: path.join(os.homedir(), "Library", "Fonts"),
    linux: path.join(os.homedir(), ".local", "share", "fonts"),
  }[process.platform];
  const source = (file) => path.join(context.extensionPath, "fonts", file);
  if (!dir) {
    FILES.forEach((file) => vscode.env.openExternal(vscode.Uri.file(source(file))));
    return;
  }
  fs.mkdirSync(dir, { recursive: true });
  const installed = fs.readdirSync(dir).filter((file) => /^Geist[-_[]/i.test(file));
  const has = (italic) => installed.some((file) => /italic/i.test(file) === italic);
  const missing = FILES.filter((file) => !has(/italic/i.test(file)));
  missing.forEach((file) => fs.copyFileSync(source(file), path.join(dir, file)));
  vscode.window.showInformationMessage(
    missing.length
      ? `Installed ${missing.join(" and ")} in ${dir}. Restart VS Code to use it.`
      : `Geist is already installed in ${dir}.`,
  );
}

async function useGeist() {
  if (!vscode.extensions.getExtension(CUSTOM_UI_STYLE)) {
    const choice = await vscode.window.showInformationMessage(
      "VS Code needs Custom UI Style to change its interface font.",
      "Install Custom UI Style",
    );
    if (choice) {
      await vscode.commands.executeCommand("workbench.extensions.installExtension", CUSTOM_UI_STYLE);
      vscode.window.showInformationMessage(
        "Run “icedcn: Use Geist for the Interface” again once Custom UI Style has loaded.",
      );
    }
    return;
  }
  await vscode.workspace.getConfiguration().update(SETTING, FONT, vscode.ConfigurationTarget.Global);
  vscode.window.showInformationMessage(
    "Set the interface font to Geist. Run “Custom UI Style: Reload” if VS Code doesn't restart.",
  );
}

module.exports = { activate };
