#!/usr/bin/env python3
"""Format the Rust fences in the browser's snippets exactly as `cargo fmt` would.

The snippets' `rustfmt.toml` sets the width of a code panel, merges imports
from the same module and lets a trailing closure or macro stay on its call's
line; everything else is rustfmt's defaults.
"""

import argparse
from pathlib import Path
import re
import subprocess
import sys
import textwrap


FENCE = re.compile(r"(?m)^(```rust[^\n]*\n)(.*?)^(```)", re.DOTALL)
RAW_STRING = re.compile(r'\b(?:b|c)?r(#{0,255})".*?"\1', re.DOTALL)
ITEM = re.compile(r"(?m)^(?:pub(?:\([^)]*\))? )?(?:const|static|fn|struct|enum|impl|mod|type|trait) ")
SNIPPETS = "examples/browser/snippets"

# The widths `use_small_heuristics = "Default"` derives from `max_width`.
HEURISTICS = {
    "fn_call_width": 0.6,
    "attr_fn_like_width": 0.7,
    "struct_lit_width": 0.18,
    "struct_variant_width": 0.35,
    "array_width": 0.6,
    "chain_width": 0.6,
    "single_line_if_else_max_width": 0.5,
    "single_line_let_else_max_width": 0.5,
}


class Rustfmt:
    def __init__(self, root):
        self.binary = subprocess.check_output(["rustup", "which", "rustfmt"], text=True, cwd=root)
        self.config = root / SNIPPETS / "rustfmt.toml"
        command = [self.binary.strip(), "--edition", "2024", "--config-path", str(self.config)]
        self.command = command + ["--emit", "stdout"]
        output = subprocess.check_output(
            command + ["--print-config", "current", "snippet.rs"], text=True, cwd=root
        )
        config = dict(line.split(" = ", 1) for line in output.splitlines() if " = " in line)
        assert config["use_small_heuristics"] == '"Default"', "only Default heuristics are mirrored"
        self.width = int(config["max_width"])

    def format(self, source):
        # rustfmt never breaks a string literal. Break the ones that overflow, then
        # let rustfmt lay out the code around them again.
        formatted = self.rustfmt(source)
        for _ in range(3):
            wrapped = wrap_strings(formatted, self.width)
            if wrapped == formatted:
                return formatted
            formatted = self.rustfmt(wrapped)
        return formatted

    def rustfmt(self, source):
        try:
            return self.block(source)
        except ValueError:
            # An expression followed by the items it uses (`code_block(OUTPUT)` then
            # `const OUTPUT`) is neither a file nor a block: format the halves apart.
            for match in ITEM.finditer(source):
                if match.start() == 0:
                    continue
                head, tail = source[: match.start()].rstrip("\n"), source[match.start() :]
                try:
                    return self.block(head + "\n") + "\n" + self.block(tail)
                except ValueError:
                    continue
            raise

    def block(self, source):
        result = subprocess.run(self.command, input=source, text=True, capture_output=True)
        if result.returncode == 0:
            return result.stdout
        # Many examples intentionally show an expression rather than a whole program.
        # Supply the wrapper's indentation up front: rustfmt can leave unfamiliar
        # macro bodies untouched, so blindly dedenting an unindented input drifts.
        # Protect multi-line raw strings, whose contents indenting would change.
        literals = []

        def protect(match):
            # Indenting a one-line literal changes nothing, and rustfmt must see its
            # real length to break the line around it the way `cargo fmt` does.
            if "\n" not in match[0]:
                return match[0]
            literals.append(match[0])
            return f"__ICEDCN_RAW_LITERAL_{len(literals) - 1}__"

        protected = RAW_STRING.sub(protect, source)
        # The wrapper indents every line by 4. Widen the line by 4 and pin the width
        # heuristics, which rustfmt derives from `max_width`, so the snippet breaks
        # exactly where it would at the top level.
        widths = [f"max_width={self.width + 4}"]
        widths += [f"{key}={int(self.width * ratio)}" for key, ratio in HEURISTICS.items()]
        result = subprocess.run(
            self.command + ["--config", ",".join(widths)],
            input="fn main() {\n" + textwrap.indent(protected, "    ") + "\n}\n",
            text=True,
            capture_output=True,
        )
        if result.returncode:
            raise ValueError(result.stderr.strip())
        lines = result.stdout.splitlines()[1:-1]
        formatted = "\n".join(line[4:] if line.startswith("    ") else line for line in lines)
        formatted += "\n"
        for index, literal in enumerate(literals):
            formatted = formatted.replace(f"__ICEDCN_RAW_LITERAL_{index}__", literal)
        return formatted


def strings(code):
    """Yield (start, end) of each plain string literal, skipping comments, chars and raw strings."""
    i = 0
    while i < len(code):
        if code.startswith("//", i):
            i = code.find("\n", i)
            if i < 0:
                return
        elif raw := RAW_STRING.match(code, i):
            if i and (code[i - 1].isalnum() or code[i - 1] == "_"):
                i += 1
                continue
            i = raw.end()
        elif char := re.match(r"'(?:\\.|[^'\\])'", code[i:]):
            i += char.end()
        elif code[i] == '"':
            end = i + 1
            while code[end] != '"':
                end += 2 if code[end] == "\\" else 1
            yield i, end + 1
            i = end + 1
        else:
            i += 1


def wrap_strings(code, width):
    """Break each string literal on a line wider than `width` with `\\` continuations.

    A continuation drops the next line's leading whitespace, so the literal's value
    is unchanged. Lines break after a space, or inside a URL after `/`, `?` or `&`.
    """
    out = []
    last = 0
    for start, end in strings(code):
        line_start = code.rfind("\n", 0, start) + 1
        line_end = code.find("\n", end)
        line_end = len(code) if line_end < 0 else line_end
        lines = code[line_start:line_end].split("\n")
        if max(map(len, lines)) <= width:
            continue
        value = re.sub(r"\\\n\s*", "", code[start + 1 : end - 1])
        column = start - line_start
        prefix = code[line_start:start]
        indent = re.match(r"\s*", prefix)[0]
        # Continue under the opening quote, unless that leaves too little room.
        hang = " " * (column + 1) if column + 1 <= width // 2 else indent + "    "
        pieces = re.findall(r"[^ /?&]*(?:[ /?&]|$)", value)
        pieces = [piece for piece in pieces if piece]
        wrapped = []
        current = '"'
        room = width - column
        for piece in pieces:
            if len(current) + len(piece) + 2 > room and current.strip('"'):
                wrapped.append(current + "\\")
                current = hang
                room = width
            current += piece
        wrapped.append(current + '"')
        literal = "\n".join(wrapped)
        if re.sub(r"\\\n\s*", "", literal) != '"' + value + '"':
            raise ValueError(f"wrapping changed a string: {value[:40]}")
        out.append(code[last:start] + literal)
        last = end
    out.append(code[last:])
    return "".join(out)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("paths", nargs="*", type=Path)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    paths = args.paths or sorted((root / SNIPPETS).glob("*.md"))
    rustfmt = Rustfmt(root)
    changed = 0
    failures = 0
    for path in paths:
        source = path.read_text()
        try:
            formatted = FENCE.sub(lambda match: match[1] + rustfmt.format(match[2]) + match[3], source)
        except ValueError as error:
            print(f"{path}: {error}", file=sys.stderr)
            failures += 1
            continue
        if source != formatted:
            changed += 1
            if args.check:
                print(path)
            else:
                path.write_text(formatted)
    print(f"{changed} snippets {'need formatting' if args.check else 'formatted'}; {failures} errors")
    return 1 if failures or (args.check and changed) else 0


if __name__ == "__main__":
    sys.exit(main())
