"""Time what counting a budget's asks costs a write, over a short and a long history.

    python -m bench.budget_time [history]

A vault is made in a temporary folder with a provider that is a small local program printing a
fixed answer, a ticket, and a scribe with a budget of asks that watches the ticket and asks on
every change. The vault is given a history of plain writes by three names (600 by default).
Then the ticket is written twenty times, each write waking the scribe for one budgeted ask, and
the count of the scribe's asks is read twenty times on its own. Git subprocesses are counted
and timed by subcommand. Nothing is written to the repository.
"""

from __future__ import annotations

import os
import sys
import tempfile
import time
from collections import defaultdict
from pathlib import Path

from conky import Vault, git

AT = "2026-01-01T00:00:00Z"
NAMES = ("alice", "bob", "carol")
ASKS = 20
PROGRAM = "import sys\nsys.stdin.read()\nprint('noted')\n"


def main() -> None:
    history = int(sys.argv[1]) if len(sys.argv) > 1 else 600
    os.environ["CONKY_PROVIDER"] = "none"
    os.environ["CONKY_CACHE"] = "off"
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        (folder / "model.py").write_text(PROGRAM, encoding="utf-8")
        os.environ["CONKY_COMMAND_STAND"] = f"{sys.executable} -I {folder / 'model.py'}"
        vault = Vault.init(folder / "vault", folder / "keys")
        for number in range(history):
            name = NAMES[number % len(NAMES)]
            vault.write(f"note-{number % 40}", {"n": number}, actor=name, at=AT)
        vault.write("helper", {"api": "command", "command": "stand"}, actor="alice", at=AT)
        vault.write("ticket", {"n": 0}, actor="alice", at=AT)
        ask = {"provider": "helper", "prompt": "Seen ![[ticket#n]].", "into": "said"}
        watch = [{"on": "ticket", "when": "true", "ask": ask}]
        changes = {"watch": watch, "budget": {"asks": ASKS * 2}}
        vault.write("scribe", changes, actor="alice", at=AT)

        spent: dict[str, list[float]] = defaultdict(list)
        real = git._run

        def timed(args: list[str], *rest: object, **more: object) -> object:
            started = time.perf_counter()
            try:
                return real(args, *rest, **more)  # type: ignore[arg-type]
            finally:
                words = [a for a in args[1:] if not a.startswith("-") and "=" not in a]
                command = words[0] if args[0] == "git" else Path(args[0]).name
                spent[command].append(time.perf_counter() - started)

        git._run = timed  # type: ignore[assignment]
        started = time.perf_counter()
        for number in range(1, ASKS + 1):
            vault.write("ticket", {"n": number}, actor="alice", at=AT)
        writes = time.perf_counter() - started
        git._run = real  # type: ignore[assignment]

        started = time.perf_counter()
        for _ in range(ASKS):
            counted = vault._asks("scribe", vault._load("scribe"))
        counts = time.perf_counter() - started

        print(f"{history + 3} commits before, {counted['spent']} asks spent")
        print(f"{ASKS} budgeted writes: {1000 * writes / ASKS:.1f} ms a write")
        print(f"{ASKS} counts read alone: {1000 * counts / ASKS:.2f} ms a count")
        for command, times in sorted(spent.items(), key=lambda kv: -sum(kv[1])):
            print(
                f"  git {command}: {len(times)} calls, {1000 * sum(times) / len(times):.1f} ms "
                f"each, {1000 * sum(times):.0f} ms in all"
            )


if __name__ == "__main__":
    main()
