#!/usr/bin/env python3
"""Verify public pair verdicts and the budget stop on the frozen exports."""

import argparse
import gzip
import hashlib
import resource
import time
from pathlib import Path

import arris

EXPECTED = {
    "torsion_spring_011508_s20260505": (("Face", 0), ("Edge", 5)),
    "torsion_spring_000709_s20260505": (("Edge", 5), ("Face", 6)),
    "torsion_spring_015606_s20260505": (("Face", 3), ("Edge", 7)),
    "gridfinity_bin_003403_s20260505": None,
}


def check_budget(model, parts):
    def body_hashes():
        return [hashlib.sha256(model.write_body(body)).hexdigest() for body in parts]

    before = body_hashes()
    for _ in range(2):
        try:
            model.interference(*parts, budget=16)
        except arris.Interrupted as error:
            assert (error.by, error.steps) == ("budget", 16)
        else:
            raise AssertionError("budget allowed the query to finish")
        assert body_hashes() == before
    print("Interrupted twice at 16 steps. Input body SHA-256:", *before)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("exports", type=Path)
    parser.add_argument("stem", choices=EXPECTED)
    parser.add_argument("--budget-only", action="store_true")
    args = parser.parse_args()
    step = gzip.decompress((args.exports / f"{args.stem}.step.gz").read_bytes()).decode()
    resource.setrlimit(resource.RLIMIT_AS, (512 << 20,) * 2)
    start = time.monotonic()
    model = arris.Model()
    parts = [solid.body for solid in model.read_step(step).solids]
    assert len(parts) == 2 and all(part is not None for part in parts)
    if args.stem == "torsion_spring_011508_s20260505":
        check_budget(model, parts)
    if args.budget_only:
        assert args.stem == "torsion_spring_011508_s20260505"
        return
    expected = EXPECTED[args.stem]
    try:
        result = model.interference(*parts)
    except arris.OpUnsupportedError as error:
        entities = tuple((type(entity).__name__, entity.index) for entity in (error.a, error.b))
        assert entities == expected, str(error)
        print(type(error).__name__, str(error))
    else:
        assert expected is None and result.kind == "apart", result.kind
        print(result.kind)
    peak = next(
        line for line in Path("/proc/self/status").read_text().splitlines()
        if line.startswith("VmPeak:")
    )
    print(f"{time.monotonic() - start:.3f} s", peak)


if __name__ == "__main__":
    main()
