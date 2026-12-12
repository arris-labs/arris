"""Write the Step 1 report from the exact direct replay captures."""

import argparse
import json
from pathlib import Path

CASES = (
    ("3-72", "fillet", 0.025),
    ("0-96", "chamfer", 0.022),
    ("2-12", "fillet", None),
)


def report(directory):
    data = json.loads((directory / "arris.json").read_text())
    data["full"] = {
        file.stem: file.read_text().splitlines()
        for file in sorted(directory.glob("*.txt"))
        if file.stem in ("positive", "negative", "result")
    }
    return data


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("capture", type=Path)
    parser.add_argument("fixtures", type=Path)
    args = parser.parse_args()
    for chunk, operation, size in CASES:
        evidence = {
            "historical_af8a24ec": report(args.capture / "historical" / chunk),
            "initial_983fbe84": report(args.capture / "current" / chunk),
        }
        if size is not None:
            evidence["initial_983fbe84_control"] = {
                "size": size,
                **report(args.capture / "current" / f"{chunk}-control"),
            }
        slug = f"split-side-dec11-{operation}-{chunk}"
        path, = args.fixtures.glob(f"*/{slug}/arris.json")
        path.write_text(json.dumps(evidence, indent=2) + "\n")
