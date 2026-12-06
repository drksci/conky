"""Time how long a vault of about a hundred pages takes to read, over the golden fixture.

    python -m bench.parse_time

The golden vault's pages are copied under new names to make a hundred, then every page is read
through the vault twenty times, as a long run does when each write's reflexes read them all.
Nothing is written to the repository; the vault is made in a temporary folder.
"""

from __future__ import annotations

import json
import subprocess
import tempfile
import time
from pathlib import Path

from conky import Vault

GOLDEN = Path(__file__).resolve().parent.parent / "tests" / "golden"
PAGES = 100
PASSES = 20


def main() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        subprocess.run(
            ["git", "clone", "-q", str(GOLDEN / "v1.bundle"), str(folder / "vault")], check=True
        )
        vault = Vault(folder / "vault", folder / "keys")
        texts = list(json.loads((GOLDEN / "v1.pages.json").read_text(encoding="utf-8")).values())
        for number in range(PAGES):
            (vault.pages_dir / f"copy-{number:03}.md").write_text(
                texts[number % len(texts)], encoding="utf-8"
            )
        started = time.perf_counter()
        for _ in range(PASSES):
            found = vault._all()  # noqa: SLF001
        seconds = time.perf_counter() - started
        print(f"{len(found)} pages read {PASSES} times: {seconds:.3f} s")


if __name__ == "__main__":
    main()
