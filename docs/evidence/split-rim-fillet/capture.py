"""Condense the ten pre-fix captures. Run with ARRIS_SPLIT_RIM_CAPTURE set."""

import json
import os
from pathlib import Path

root = Path(os.environ["ARRIS_SPLIT_RIM_CAPTURE"])
draws = {}
for key in ("13_2_35", "12_1_17", "13_0_91", "13_1_110", "14_1_52"):
    variants = {}
    for name, suffix in (("default", "_control"), ("nominal", "")):
        directory = root / (key + suffix)
        capture = json.loads((directory / "arris.json").read_text())
        result = capture.pop("blend")
        if "built" in result:
            result["full"] = (directory / "result.txt").read_text().strip()
        variants[name] = result
        if not suffix:
            assert capture == draws[key]
        draws[key] = capture
    draws[key]["variants"] = variants
print(json.dumps(draws, indent=2))
