"""Collect the split-rim native NX verdicts and measures in fixture units."""

import hashlib
import json
import math
import sys
from pathlib import Path


SCALE = 100


def load(path):
    return json.loads(path.read_text())


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def unscaled(body):
    return {
        "solid": body["solid"],
        "faces": body["faces"],
        "edges": body["edges"],
        "volume": body["volume"] / SCALE ** 3,
        "area": body["area"] / SCALE ** 2,
        "centroid": [value / SCALE for value in body["centroid"]],
        "inertia": [[value / SCALE ** 5 for value in row] for row in body["inertia"]],
    }


def same_measure(first, second):
    # NX's integration can vary a few last-place bits between sessions.
    def close(a, b):
        return math.isclose(a, b, rel_tol=1e-14)

    return (
        all(first[key] == second[key] for key in ("solid", "accuracy", "faces", "edges"))
        and all(close(first[key], second[key]) for key in ("volume", "area"))
        and all(close(a, b) for a, b in zip(first["centroid"], second["centroid"], strict=True))
        and all(close(a, b) for ra, rb in zip(first["inertia"], second["inertia"], strict=True)
                for a, b in zip(ra, rb, strict=True))
    )


def case_record(capture, label):
    slug = f"arris-split-side-fillet-{label}-x{SCALE}"
    base = capture / "nx" / slug
    record = load(base / "nx.json")
    job = load(base / "job.json")
    source = record["nx"]
    operand = record["import"]
    assert (source["version"], source["build"], source["journal"]) == ("NX v2506", "9120", "62c6209")
    assert operand["solid"] and operand["accuracy"] == 1.0 and record["edges_found"] == [1]
    result = {
        "radius": job["radius"] / SCALE,
        "job_sha256": sha256(base / "job.json"),
        "operand_sha256": sha256(base / "operand.step"),
        "chain_edges": record["edges_chained"],
        "verdict": record["verdict"],
        "why": record["why"],
        "warnings": record["warnings"],
        "operand": unscaled(operand),
    }
    if record["verdict"] == "refuses":
        assert record["result"] is None
        return result
    assert record["verdict"] in ("builds", "export-failed"), record["why"]
    body = record["result"]
    assert body["solid"] and body["accuracy"] == operand["accuracy"]
    native = load(capture / "nx-residuals" / f"{slug}-residuals" / "nx.json")
    diagnostic = Path(__file__).with_name("nx_diagnostics.py")
    assert native["nx"]["journal"] == source["journal"] + "+" + sha256(diagnostic)[:12]
    assert native["verdict"] == "builds", native["why"]
    assert native["edges_chained"] == record["edges_chained"]
    assert same_measure(native["import"], operand)
    assert same_measure(native["result"], body)
    result["result"] = unscaled(body)
    result["delta"] = {
        "volume": (body["volume"] - operand["volume"]) / SCALE ** 3,
        "area": (body["area"] - operand["area"]) / SCALE ** 2,
    }
    result["residual_journal"] = native["nx"]["journal"]
    result["ball_residuals"] = native["ball_residual"]
    return result


if __name__ == "__main__":
    capture = Path(sys.argv[1])
    print(json.dumps({
        "nx": "NX v2506 build 9120",
        "nx_distill": "62c6209",
        "scale": SCALE,
        "mass_property_accuracy": 1.0,
        "cases": {label: case_record(capture, label)
                  for label in ("dec10-overrun", "dec10-control", "dec07-seam")},
    }, indent=2))
