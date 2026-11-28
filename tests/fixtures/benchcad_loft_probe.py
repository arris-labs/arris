"""Replay the BenchCAD loft fixtures with arris-gym and a local release wheel."""

import argparse
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess
import sys
from time import perf_counter


def provenance_summary(provenance):
    def label(item):
        return re.sub(r"\bmodel=\d+, ", "", repr(item))

    record = {
        "generated": [
            (label(origin), [label(entity) for entity in entities])
            for origin, entities in provenance.generated
        ],
        "modified": [
            (label(origin), [label(entity) for entity in entities])
            for origin, entities in provenance.modified
        ],
        "deleted": [label(entity) for entity in provenance.deleted],
    }
    return {
        "counts": {kind: len(rows) for kind, rows in record.items()},
        "sha256": sha256(json.dumps(record, sort_keys=True).encode()).hexdigest(),
    }


def stages(source, control):
    import arris

    seconds = {}

    def timed(name, function, *args):
        start = perf_counter()
        result = function(*args)
        seconds[name] = perf_counter() - start
        return result

    namespace = {}
    timed("build", exec, source, namespace)
    solid = namespace["result"]
    if control:
        (solid,) = solid._solids()
    data = timed("write_body", solid.model.write_body, solid.body)
    model = arris.Model()
    body = timed("read_body", model.read_body, data).body
    report = timed("check_full", model.check, body, "full")
    mass = timed("mass_properties", model.mass_properties, body)
    bounds = timed("bounds", model.bounds, body)
    euler = report.euler
    return {
        "arris": arris.__version__,
        "program_sha256": sha256(source.encode()).hexdigest(),
        "body_sha256": sha256(data).hexdigest(),
        "seconds": seconds,
        "report": {
            "ok": report.ok,
            "euler": {
                name: getattr(euler, name)
                for name in ("vertices", "edges", "faces", "loops", "shells", "genus")
            },
            "violations": [str(row) for row in report.violations],
            "unchecked": [str(row) for row in report.unchecked],
        },
        "measures": {
            "volume": mass.volume,
            "area": mass.area,
            "centroid": mass.centroid,
            "inertia": mass.inertia,
            "bounds": bounds,
            "solids": euler.shells,
        },
        "face_kinds": Counter(model.surface(face).kind for face in model.faces(body)),
        "provenance": provenance_summary(solid.provenance),
    }


def worker(source, control):
    # arris_gym.run caches successful results in a process-wide sandbox.
    child = subprocess.run(
        [
            sys.executable,
            "-c",
            """
import json
import sys

import arris_gym

source = sys.stdin.read()
if sys.argv[1] == "cq":
    result = arris_gym.run(source, dialect="cq", timeout=30)
else:
    result = arris_gym.run(source, dialect="arris", timeout=30)
record = result.model_dump(mode="json", exclude={"body"})
record["body_sha256"] = result.body.sha256 if result.body else None
print(json.dumps(record))
""",
            "cq" if control else "arris",
        ],
        input=source,
        text=True,
        stdout=subprocess.PIPE,
        check=True,
    )
    return json.loads(child.stdout)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixtures", nargs="+", type=Path)
    parser.add_argument("--stages", action="store_true", help="time the stages without a deadline")
    parser.add_argument("--repeat", type=int, default=1, help="fresh sandbox runs per fixture")
    controls = parser.add_mutually_exclusive_group()
    controls.add_argument("--discard", action="store_true", help="build the loft and return a box")
    controls.add_argument("--control", action="store_true", help="read the arris-gym loft runtime contexts")
    args = parser.parse_args()
    if args.repeat < 1:
        parser.error("--repeat must be positive")

    failed = False
    for fixture in args.fixtures:
        if args.control:
            source = json.loads(fixture.read_text())["curved-side-limit"]["program"]
        else:
            source = (fixture / "program.py").read_text()
        if args.discard:
            source += (
                "\nfrom arris.build import Solid\n"
                "result = Solid.box((0, 0, 0), (1, 1, 1))\n"
            )
        for _ in range(args.repeat):
            if args.stages:
                if args.control:
                    source = source.replace("import cadquery as cq", "import arris_gym.cq as cq")
                result = stages(source, args.control)
                failed |= not result["report"]["ok"]
            else:
                result = worker(source, args.control)
                failed |= (
                    result["status"] != "ok"
                    or result["seconds"] >= 30
                    or bool(result["violations"])
                )
            print(json.dumps({"path": str(fixture), **result}), flush=True)
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
