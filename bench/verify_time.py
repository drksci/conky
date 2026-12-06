"""Time `verify` over a vault with a long history, checked in one range and in several.

    python -m bench.verify_time [writes]

A vault is made in a temporary folder and given a history of plain writes by three names
(1,200 by default), then verified with CONKY_VERIFY_JOBS set to 1 and left to its default.
Most of a verify is one ssh-keygen per commit to check its signature. Nothing is written to the
repository.
"""

from __future__ import annotations

import os
import sys
import tempfile
import time
from pathlib import Path

from conky import Vault
from conky.git import JOBS_VARIABLE

AT = "2026-01-01T00:00:00Z"
NAMES = ("alice", "bob", "carol")


def timed(vault: Vault, jobs: str | None) -> float:
    if jobs is None:
        os.environ.pop(JOBS_VARIABLE, None)
    else:
        os.environ[JOBS_VARIABLE] = jobs
    started = time.perf_counter()
    vault.verify()
    return time.perf_counter() - started


def main() -> None:
    writes = int(sys.argv[1]) if len(sys.argv) > 1 else 1200
    os.environ["CONKY_PROVIDER"] = "none"
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        vault = Vault.init(folder / "vault", folder / "keys")
        for number in range(writes):
            actor = NAMES[number % len(NAMES)]
            vault.write(f"note-{number % 40}", {"n": number}, actor=actor, at=AT)
        one = timed(vault, "1")
        many = timed(vault, None)
        print(
            f"{writes} commits on {os.cpu_count()} cores: one range {one:.2f} s, "
            f"default {many:.2f} s"
        )


if __name__ == "__main__":
    main()
