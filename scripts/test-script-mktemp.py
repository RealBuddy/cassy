#!/usr/bin/env python3
"""Reject shell mktemp calls without a portable template under scripts/."""

from pathlib import Path
import re
import subprocess
import sys

SOURCE_SUFFIXES = {".sh", ".bash", ".py", ".js", ".mjs", ".yaml", ".yml"}
COMMAND = re.compile(
    r"""(?:^|\$\(|\x60|[;&|]|\b(?:if|elif|then|else|do)\b)[ \t]*"""
    r"""(?:(?:!|command|exec|env|[A-Za-z_]\w*=[^ \t]+)[ \t]+)*"""
    r"""["']?(?:[\w./-]*/)?mktemp["']?(?=$|[ \t)\x60;|&<>])"""
)
NO_TEMPLATE = re.compile(
    r"""(?:[ \t]+-[-A-Za-z]+)*[ \t]*(?=$|[)\x60;|&<>#])"""
    r"""|(?:[ \t]+-[-A-Za-z]+)*[ \t]+-[A-Za-z]*t[A-Za-z]*(?=$|[ \t)\x60;|&<>])"""
)


def main() -> int:
    tracked = subprocess.check_output(["git", "ls-files", "-z", "--", "scripts/"])
    failed = False
    for entry in tracked.split(b"\0"):
        if not entry:
            continue
        path = Path(entry.decode())
        if path.suffix not in SOURCE_SUFFIXES or not path.is_file():
            continue
        for number, line in enumerate(path.read_text().splitlines(), 1):
            if line.lstrip().startswith("#"):
                continue
            if any(NO_TEMPLATE.match(line, call.end()) for call in COMMAND.finditer(line)):
                print(f"{path}:{number}: use cas_mktemp or pass an explicit path template to mktemp",
                      file=sys.stderr)
                failed = True
    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
