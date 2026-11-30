#!/usr/bin/env python3
"""Validador de enlaces internos markdown con autotest.

Uso:
  python3 scripts/check-docs.py [--root RUTA]
  python3 scripts/check-docs.py --self-test

--self-test crea un árbol temporal con un enlace roto y verifica que el
validador lo detecta (y que un árbol correcto pasa).
"""

from __future__ import annotations

import argparse
import re
import sys
import tempfile
from pathlib import Path

LINK_RE = re.compile(r"\[[^\]]*\]\(([^)]+)\)")
SKIP_DIRS = {".git", "target", "node_modules", ".next", "dist", "out", "coverage"}


def iter_markdown(root: Path):
    for p in root.rglob("*.md"):
        if any(part in SKIP_DIRS for part in p.parts):
            continue
        yield p


def check(root: Path) -> list[str]:
    errors: list[str] = []
    for md in iter_markdown(root):
        try:
            text = md.read_text(encoding="utf-8", errors="replace")
        except OSError as exc:
            errors.append(f"{md}: no legible: {exc}")
            continue
        for raw in LINK_RE.findall(text):
            link = raw.strip().split()[0] if raw.strip() else ""
            if link.startswith(("#", "http://", "https://", "mailto:")):
                continue
            # Quitar ancla y query.
            target_part = link.split("#", 1)[0].split("?", 1)[0]
            if not target_part:
                continue
            target = (md.parent / target_part).resolve()
            if not target.exists():
                errors.append(f"{md.relative_to(root)}: enlace roto -> {link}")
    return errors


def self_test() -> int:
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "a.md").write_text("[ok](./b.md)\n", encoding="utf-8")
        (root / "b.md").write_text("# b\n", encoding="utf-8")
        if check(root):
            print("self-test FAIL: árbol correcto reportó errores", file=sys.stderr)
            return 1

        (root / "a.md").write_text("[roto](./no-existe.md)\n", encoding="utf-8")
        errors = check(root)
        if not errors or "no-existe.md" not in errors[0]:
            print("self-test FAIL: enlace roto no detectado", file=sys.stderr)
            return 1
    print("self-test OK: detecta enlaces rotos y acepta árbol válido")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default=".", help="raíz del repositorio")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    root = Path(args.root).resolve()
    errors = check(root)
    if errors:
        for e in errors:
            print(f"❌ {e}", file=sys.stderr)
        return 1
    print("✓ Enlaces internos OK (check-docs.py)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())