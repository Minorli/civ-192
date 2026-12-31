#!/usr/bin/env python3
"""Zero-emoji and canonical game-fidelity guard for civ-192.

Scans repository text files and exits non-zero with exact file:line:col
diagnostics if any Unicode emoji codepoint or forbidden non-game Book 2/3
term appears outside explicit negative-rule documentation files.
"""

from __future__ import annotations

import argparse
import os
import subprocess
import sys
from pathlib import Path
from typing import Iterable, List, Tuple

# Unicode codepoint ranges disallowed under the 0-Emoji editorial policy.
EMOJI_RANGES: Tuple[Tuple[int, int, str], ...] = (
    (0x1F600, 0x1F64F, "Emoticons"),
    (0x1F300, 0x1F5FF, "Misc Symbols and Pictographs"),
    (0x1F680, 0x1F6FF, "Transport and Map Symbols"),
    (0x1F7E0, 0x1F7FF, "Colored Geometric Emoji"),
    (0x1F900, 0x1F9FF, "Supplemental Symbols and Pictographs"),
    (0x1FA00, 0x1FA6F, "Chess Symbols"),
    (0x1FA70, 0x1FAFF, "Symbols and Pictographs Extended-A"),
    (0x1F1E6, 0x1F1FF, "Regional Indicator Flag"),
    (0x2600, 0x26FF, "Misc Symbols"),
    (0x2700, 0x27BF, "Dingbats"),
    (0xFE0F, 0xFE0F, "Variation Selector-16 (emoji presentation)"),
    (0x20E3, 0x20E3, "Combining Enclosing Keycap"),
)

# Non-game Book 2/3 terms barred outside explicit negative-rule docs.
FORBIDDEN_TERMS: Tuple[str, ...] = (
    "\u4e8c\u5411\u7b94",       # dual-vector foil
    "\u6c34\u6ef4",             # droplet probe
    "\u53e4\u7b5d\u884c\u52a8", # Operation Guzheng
)

# Files allowed to mention forbidden terms solely to document exclusions.
TERM_ALLOWLIST: frozenset[str] = frozenset(
    {
        "AGENTS.md",
        "docs/CANONICAL_GAME_FIDELITY.md",
        "scripts/verify_zero_emoji.py",
    }
)

SKIP_DIRS: frozenset[str] = frozenset(
    {
        ".git",
        "target",
        "node_modules",
        "dist",
        ".godot",
        "builds",
    }
)

BINARY_EXTENSIONS: frozenset[str] = frozenset(
    {
        ".png",
        ".jpg",
        ".jpeg",
        ".gif",
        ".webp",
        ".ico",
        ".bmp",
        ".tiff",
        ".woff",
        ".woff2",
        ".ttf",
        ".otf",
        ".eot",
        ".pdf",
        ".zip",
        ".tar",
        ".gz",
        ".bz2",
        ".xz",
        ".7z",
        ".dmg",
        ".exe",
        ".dll",
        ".so",
        ".dylib",
        ".a",
        ".lib",
        ".o",
        ".obj",
        ".pck",
        ".wasm",
        ".db",
        ".db-shm",
        ".db-wal",
        ".sqlite",
        ".sqlite3",
        ".bin",
        ".mp3",
        ".ogg",
        ".wav",
        ".mp4",
        ".webm",
    }
)


def classify_emoji(cp: int) -> str | None:
    for start, end, label in EMOJI_RANGES:
        if start <= cp <= end:
            return label
    return None


def has_skip_dir(rel_path: Path) -> bool:
    return any(part in SKIP_DIRS for part in rel_path.parts[:-1])


def is_binary_file(path: Path) -> bool:
    if path.suffix.lower() in BINARY_EXTENSIONS:
        return True
    try:
        with path.open("rb") as fh:
            chunk = fh.read(8192)
    except OSError:
        return True
    return b"\x00" in chunk


def iter_repo_files(root: Path) -> Iterable[Path]:
    """Enumerate tracked and non-ignored files via git, falling back to os.walk."""
    try:
        proc = subprocess.run(
            ["git", "-C", str(root), "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
            check=True,
            capture_output=True,
        )
        seen: set[str] = set()
        for raw in proc.stdout.split(b"\x00"):
            if not raw:
                continue
            rel_str = raw.decode("utf-8", errors="surrogateescape")
            if rel_str in seen:
                continue
            seen.add(rel_str)
            rel_path = Path(rel_str)
            if has_skip_dir(rel_path):
                continue
            full_path = root / rel_path
            if full_path.is_file() and not full_path.is_symlink():
                yield full_path
        return
    except (OSError, subprocess.CalledProcessError):
        pass

    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = sorted(d for d in dirnames if d not in SKIP_DIRS)
        for name in sorted(filenames):
            full_path = Path(dirpath) / name
            if full_path.is_file() and not full_path.is_symlink():
                yield full_path


def scan_file(path: Path, rel_posix: str) -> List[str]:
    findings: List[str] = []
    if is_binary_file(path):
        return findings

    try:
        text = path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError):
        # Skip non-UTF-8 files (e.g. legacy binary assets without known extension).
        return findings

    check_terms = rel_posix not in TERM_ALLOWLIST

    for lineno, line in enumerate(text.splitlines(), start=1):
        for col, ch in enumerate(line, start=1):
            label = classify_emoji(ord(ch))
            if label is not None:
                findings.append(
                    f"{rel_posix}:{lineno}:{col}: [EMOJI] U+{ord(ch):04X} ({label})"
                )
        if check_terms:
            for term in FORBIDDEN_TERMS:
                start = 0
                while True:
                    idx = line.find(term, start)
                    if idx == -1:
                        break
                    findings.append(
                        f"{rel_posix}:{lineno}:{idx + 1}: [CANON] forbidden non-game term '{term}'"
                    )
                    start = idx + len(term)

    return findings


def main(argv: List[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Verify zero emojis and canonical game-fidelity boundaries in civ-192."
    )
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).resolve().parent.parent,
        help="Repository root directory to scan (default: parent of scripts/).",
    )
    args = parser.parse_args(argv)
    root = args.root.resolve()

    if not root.is_dir():
        print(f"verify_zero_emoji: repository root does not exist: {root}", file=sys.stderr)
        return 2

    all_findings: List[str] = []
    scanned = 0

    for full_path in sorted(iter_repo_files(root)):
        rel_posix = full_path.relative_to(root).as_posix()
        if is_binary_file(full_path):
            continue
        scanned += 1
        all_findings.extend(scan_file(full_path, rel_posix))

    if all_findings:
        for item in all_findings:
            print(item, file=sys.stderr)
        print(
            f"verify_zero_emoji: FAILED ({len(all_findings)} violation(s) across {scanned} file(s))",
            file=sys.stderr,
        )
        return 1

    print(f"verify_zero_emoji: OK ({scanned} files scanned)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
