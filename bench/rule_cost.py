"""Time rule start-up and evaluation: python bench/rule_cost.py (run before and after a change)."""

import statistics
import subprocess
import sys
import time

from conky import rules

rule = 'a.size() > 1 && b == "x" || c in [1, 2, 3]'
vars_ = {"a": [1, 2], "b": "y", "c": 2}


def start_up() -> float:
    times = []
    for _ in range(7):
        t = time.perf_counter()
        subprocess.run([sys.executable, "-c", "import conky.cli"], check=True)
        times.append(time.perf_counter() - t)
    return statistics.median(times) * 1000


rules.evaluate(rule, vars_)
t = time.perf_counter()
for _ in range(2000):
    rules.evaluate(rule, vars_)
each = (time.perf_counter() - t) / 2000 * 1000
print(f"import conky.cli: {start_up():.0f} ms (median of 7); evaluate: {each:.3f} ms")
