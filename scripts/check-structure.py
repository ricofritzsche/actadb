#!/usr/bin/env python3
"""Check Rust file structure using only the Python standard library."""

import argparse
import os
from pathlib import Path
import re
import sys
import time


LEXEME = re.compile(
    r'(?P<space>\s+)|(?P<comment>//[^\n]*|/\*)'
    r'|(?P<raw>(?:br|cr|r)(?P<hashes>\#*)")'
    r'|(?P<string>(?:b|c)?"(?:\\[\s\S]|[^"\\])*")'
    r"|(?P<char>b?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])')"
    r'|(?P<word>(?:r\#)?[^\W\d]\w*)|(?P<symbol>.)',
    re.DOTALL,
)
PAIRS = {"(": ")", "[": "]", "{": "}"}


def tokenize(source):
    """Return (text, line) tokens, treating literals as opaque tokens."""
    tokens = []
    position = 0
    line = 1
    while position < len(source):
        match = LEXEME.match(source, position)
        end = match.end()
        kind = match.lastgroup
        value = match.group()
        if kind == "comment" and value == "/*":
            depth = 1
            while depth and end < len(source):
                if source.startswith("/*", end):
                    depth += 1
                    end += 2
                elif source.startswith("*/", end):
                    depth -= 1
                    end += 2
                else:
                    end += 1
        elif kind == "raw":
            terminator = '"' + match.group("hashes")
            closing = source.find(terminator, end)
            end = len(source) if closing < 0 else closing + len(terminator)
        if kind not in {"space", "comment"}:
            token = "<literal>" if kind in {"raw", "string", "char"} else value
            tokens.append((token, line))
        line += source.count("\n", position, end)
        position = end
    return tokens


def after_group(tokens, position):
    """Return the index after a balanced delimiter group."""
    stack = [PAIRS[tokens[position][0]]]
    position += 1
    while position < len(tokens) and stack:
        value = tokens[position][0]
        if value in PAIRS:
            stack.append(PAIRS[value])
        elif value == stack[-1]:
            stack.pop()
        position += 1
    return position


def attributes(tokens, position):
    """Skip consecutive attributes and detect an exact cfg(test) attribute."""
    test = False
    while position < len(tokens) and tokens[position][0] == "#":
        opening = position + 1
        if opening < len(tokens) and tokens[opening][0] == "!":
            opening += 1
        if opening >= len(tokens) or tokens[opening][0] != "[":
            break
        end = after_group(tokens, opening)
        contents = [value for value, _ in tokens[opening + 1 : end - 1]]
        test |= contents == ["cfg", "(", "test", ")"]
        position = end
    return position, test


def after_visibility(tokens, position):
    if position < len(tokens) and tokens[position][0] == "pub":
        position += 1
        if position < len(tokens) and tokens[position][0] == "(":
            position = after_group(tokens, position)
    return position


def after_item(tokens, position):
    """Skip a forbidden item through its body or terminating semicolon."""
    while position < len(tokens):
        value = tokens[position][0]
        if value == ";":
            return position + 1
        if value in PAIRS:
            position = after_group(tokens, position)
            if value == "{":
                if position < len(tokens) and tokens[position][0] == ";":
                    position += 1
                return position
        else:
            position += 1
    return position


def violations(path, source):
    """Return (line, rule, explanation) entries for the three file rules."""
    found = []
    line_count = source.count("\n") + int(bool(source) and not source.endswith("\n"))
    if line_count > 200:
        found.append((201, 1, f"file has {line_count} lines; maximum is 200"))

    tokens = tokenize(source)
    position = 0
    while position < len(tokens):
        if tokens[position][0] != "#":
            position += 1
            continue
        end, test = attributes(tokens, position)
        item = after_visibility(tokens, end)
        if test and item + 2 < len(tokens):
            if tokens[item][0] == "mod" and tokens[item + 2][0] == "{":
                found.append((tokens[item][1], 2, "inline cfg(test) module"))
        position = max(position + 1, end)

    if path.name not in {"lib.rs", "main.rs", "mod.rs"}:
        return sorted(found)

    position = 0
    while position < len(tokens):
        position, _ = attributes(tokens, position)
        if position == len(tokens):
            break
        start = position
        item = after_visibility(tokens, position)
        if item < len(tokens) and tokens[item][0] == "use":
            # Import trees may contain braces; their statement ends at a semicolon.
            position = item + 1
            while position < len(tokens) and tokens[position][0] != ";":
                if tokens[position][0] in PAIRS:
                    position = after_group(tokens, position)
                else:
                    position += 1
            position = min(position + 1, len(tokens))
        elif (
            item + 2 < len(tokens)
            and tokens[item][0] == "mod"
            and tokens[item + 2][0] == ";"
        ):
            position = item + 3
        else:
            found.append((tokens[start][1], 3, "declaration file contains a forbidden item"))
            position = after_item(tokens, start)
    return sorted(found)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="directory containing Rust files")
    args = parser.parse_args()
    if not args.directory.is_dir():
        parser.error(f"not a directory: {args.directory}")

    started = time.monotonic()
    last_progress = started

    def progress(phase, count):
        nonlocal last_progress
        now = time.monotonic()
        if now - last_progress >= 2:
            print(f"{phase}: {count}; elapsed {now - started:.1f}s", file=sys.stderr)
            last_progress = now

    def walk_error(error):
        raise error

    checked = 0
    count = 0
    try:
        paths = []
        for directory, folders, names in os.walk(args.directory, onerror=walk_error):
            folders[:] = sorted(name for name in folders if name != "target")
            if Path(directory).name == "target":
                folders[:] = []
                continue
            paths.extend(Path(directory) / name for name in names if name.endswith(".rs"))
            progress("Finding Rust files", f"{len(paths)} found")
        for path in sorted(paths):
            for line, rule, explanation in violations(path, path.read_text(encoding="utf-8")):
                print(f"{path}:{line}: rule {rule}: {explanation}")
                count += 1
            checked += 1
            progress("Checking Rust files", f"{checked}/{len(paths)} checked")
    except (OSError, UnicodeError) as error:
        parser.error(str(error))
    print(f"Checked {checked} files.")
    return 1 if count else 0


if __name__ == "__main__":
    sys.exit(main())
