"""Time reads and writes in a vault of about a hundred pages, built from the golden fixture.

    python -m bench.parse_time

The golden vault's five pages are written again under new names, through the vault and signed,
until there are a hundred. Then every page is read through `Vault.read` five times, and the
stall's stock is written twenty times, each write running the reflexes that read every page.
Nothing is written to the repository; the vault and its keys are made in a temporary folder.
"""

from __future__ import annotations

import json
import os
import tempfile
import time
from pathlib import Path
from typing import Any

from conky import Vault
from conky.page import parse

GOLDEN = Path(__file__).resolve().parent.parent / "tests" / "golden"
PAGES = 100
READS = 5
WRITES = 20


def _fields(text: str) -> dict[str, Any]:
    found = parse(text)
    shown: dict[str, Any] = dict(found.fields)
    if found.within is not None:
        shown["within"] = found.within
    if found.rules:
        shown["rules"] = found.rules
    if found.watch:
        shown["watch"] = found.watch
    return shown


def _at(second: int) -> str:
    return time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(1_800_000_000 + second))


def main() -> None:
    os.environ.setdefault("CONKY_CACHE", "off")
    texts = json.loads((GOLDEN / "v1.pages.json").read_text(encoding="utf-8"))
    order = ["market", "stall", "depot", "journal", "sign"]
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        vault = Vault.init(folder / "vault", folder / "keys")
        tick = 0
        for number in range(PAGES):
            shape = order[number % len(order)]
            name = shape if number < len(order) else f"{shape}-{number:03}"
            text = texts[shape]
            tick += 1
            vault.write(name, _fields(text), parse(text).body, actor="baker", at=_at(tick))
        names = sorted(p.stem for p in vault.pages_dir.glob("*.md"))

        started = time.perf_counter()
        cpu = time.process_time()
        for _ in range(READS):
            for name in names:
                vault.read(name)
        reads = len(names) * READS
        read_wall = time.perf_counter() - started
        read_cpu = time.process_time() - cpu

        started = time.perf_counter()
        cpu = time.process_time()
        held = 0
        for number in range(WRITES):
            tick += 1
            held += vault.write("stall", {"stock": number % 12}, actor="baker", at=_at(tick)).ok
        write_wall = time.perf_counter() - started
        write_cpu = time.process_time() - cpu

        print(f"{len(names)} pages")
        print(
            f"{reads} reads: {read_wall:.3f} s wall, {read_cpu:.3f} s Python CPU, "
            f"{1000 * read_wall / reads:.2f} ms a read"
        )
        print(
            f"{WRITES} writes ({held} held): {write_wall:.3f} s wall, "
            f"{write_cpu:.3f} s Python CPU, {1000 * write_wall / WRITES:.1f} ms a write"
        )


if __name__ == "__main__":
    main()
