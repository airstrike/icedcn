#!/usr/bin/env python3
"""Build the component browser, public docs, and share cards for static hosting."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import runpy
import tempfile

ROOT = Path(__file__).resolve().parents[1]
TARGET = "wasm32-unknown-unknown"


def main():
    os.chdir(ROOT)
    # Fail before the expensive native/WASM builds if the image tools are absent.
    runpy.run_path(str(ROOT / "examples/browser/web/render-og.py"))
    if not shutil.which("rsvg-convert"):
        raise SystemExit("Install librsvg (rsvg-convert) to generate web share images.")
    metadata = json.loads(subprocess.check_output([
        "cargo", "metadata", "--format-version", "1", "--locked",
        "--filter-platform", TARGET,
    ]))
    packages = {p["name"]: p for p in metadata["packages"]}
    build = Path(metadata["target_directory"])
    bindgen = os.environ.get("WASM_BINDGEN", "wasm-bindgen")
    expected = packages["wasm-bindgen"]["version"]
    installed = subprocess.check_output([bindgen, "--version"], text=True).split()[-1]
    if installed != expected:
        raise SystemExit(f"Install wasm-bindgen-cli {expected} or set WASM_BINDGEN to its executable.")

    subprocess.run([
        "cargo", "build", "--locked", "--release", "--target", TARGET, "-p", "browser", "--bin", "browser",
    ], check=True)
    output = build / "browser-web"
    output.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=build) as tmp:
        tmp = Path(tmp)
        # Generate the share images and metadata from the same native views.
        previews = tmp / "previews"
        routes = json.loads(subprocess.check_output([
            "cargo", "run", "--quiet", "--locked", "-p", "browser", "--bin", "browser",
            "--", "--export-web-routes", previews,
        ]))
        subprocess.run([
            bindgen, "--target", "web", "--no-typescript", "--out-dir", tmp,
            build / TARGET / "release/browser.wasm",
        ], check=True)
        wasm = tmp / "browser_bg.wasm"
        optimized = tmp / "optimized.wasm"
        subprocess.run(["wasm-opt", "-Oz", wasm, "-o", optimized], check=True)
        js = (tmp / "browser.js").read_text()
        digest = hashlib.sha256(optimized.read_bytes() + js.encode()).hexdigest()[:16]
        wasm_name, js_name = f"browser-{digest}.wasm", f"browser-{digest}.js"
        shutil.copyfile(optimized, output / wasm_name)
        (output / js_name).write_text(js.replace("browser_bg.wasm", f"/{wasm_name}"))
        template = (ROOT / "examples/browser/web/index.html").read_text()
        html = (template.replace("BROWSER_MODULE", js_name)
                .replace("BROWSER_WASM", wasm_name)
                .replace("BROWSER_BYTES", str(optimized.stat().st_size))
                .replace("BROWSER_LOGO", (ROOT / "assets/logo.svg").read_text().strip()))
        webmetadata = runpy.run_path(str(ROOT / "examples/browser/web/webmetadata.py"))
        webmetadata["build"](routes, output, html, previews)
        (output / "font-licenses.txt").write_text("\n\n".join(
            (ROOT / path).read_text()
            for path in (
                "examples/browser/fonts/Geist-OFL.txt",
                "examples/browser/fonts/GeistMono-OFL.txt",
                "widget/fonts/InterSymbols-OFL.txt",
                "examples/browser/fonts/TwemojiMozilla-LICENSE.txt",
            )
        ))
        shutil.copyfile(ROOT / "assets/Chromium-LICENSE", output / "third-party-licenses.txt")
        # Only generated modules in this dedicated output tree are stale.
        for pattern in ("browser-*.wasm", "browser-*.js"):
            for old in output.glob(pattern):
                if old.name not in (wasm_name, js_name):
                    old.unlink()
    print(output)


if __name__ == "__main__":
    main()
