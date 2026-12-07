"""
CI gate: enforce a mutation score of at least 80% on gambix/symbolic/.

Reads Mutmut's CI stats and fails if the kill rate is below threshold.

Exit 0 = pass, Exit 1 = fail.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

THRESHOLD = 0.80  # 80% kill rate required


def main() -> None:
    stats_path = Path("mutants/mutmut-cicd-stats.json")
    try:
        stats = json.loads(stats_path.read_text(encoding="utf-8"))
        killed = stats["killed"]
        survived = stats["survived"]
    except (OSError, ValueError, KeyError, TypeError) as error:
        sys.exit(f"[FAIL] Could not read Mutmut stats from {stats_path}: {error}")

    total = survived + killed
    if total == 0:
        print("[FAIL] Mutmut returned no killed or surviving mutants.")
        sys.exit(1)

    kill_rate = killed / total
    print(f"Mutation score: {kill_rate:.1%}  ({killed}/{total} killed)")

    if kill_rate < THRESHOLD:
        print(
            f"[FAIL] CI GATE FAILED: mutation score {kill_rate:.1%} < "
            f"required {THRESHOLD:.0%}"
        )
        sys.exit(1)
    else:
        print(f"[PASS] Mutation score gate passed ({kill_rate:.1%} >= {THRESHOLD:.0%})")
        sys.exit(0)


if __name__ == "__main__":
    main()
