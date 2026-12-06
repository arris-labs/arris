"""Reproduce the full BenchCAD cross-hole report from a successful capture."""

import argparse
import hashlib
import json
from collections import Counter
from pathlib import Path

from arris_gym.fidelity import (
    AREA_REL,
    BOUNDS_ABS,
    CENTROID_DIAG,
    VOLUME_REL,
    FidelityRow,
    OracleReport,
    compare,
)
from arris_gym.sandbox import BodyRef, Dialect, ExecResult, Measures
from rescore import FAMILIES, SLICE_SHA, bounds_deltas

LIMITS = {
    "area": AREA_REL,
    "bounds": BOUNDS_ABS,
    "centroid": CENTROID_DIAG,
    "volume": VOLUME_REL,
}


def report_row(stem, captured, native_path):
    oracle = OracleReport.model_validate(captured["oracle"])
    archived = FidelityRow.model_validate(captured["archived"]["row"])
    ordinary = FidelityRow.model_validate(captured["ordinary"])
    tight = FidelityRow.model_validate(captured["tight"])
    if {row.program_sha256 for row in (archived, ordinary, tight)} != {
        oracle.program_sha256
    }:
        raise ValueError(f"{stem}: source hashes disagree")
    if captured["full"] != {"ok": True, "unchecked": 0, "violations": 0}:
        raise ValueError(f"{stem}: missing successful Full native check")

    measures = Measures.model_validate(captured["measures"])
    tight_measures = Measures.model_validate(
        {**captured["measures"], "bounds": captured["tight_bounds"]}
    )
    result = ExecResult(
        status=ordinary.status,
        message="",
        refusal=None,
        body=BodyRef(data=native_path.read_bytes(), sha256=captured["native_sha256"]),
        measures=measures,
        violations=(),
        program_sha256=ordinary.program_sha256,
        dialect=Dialect.CQ,
        versions=ordinary.versions,
        seconds=0.0,
    )
    if (
        compare(result, oracle) != ordinary
        or compare(result.model_copy(update={"measures": tight_measures}), oracle)
        != tight
    ):
        raise ValueError(f"{stem}: Gym comparison changed from the captured result")

    for mode, box in (("ordinary", measures.bounds), ("tight", tight_measures.bounds)):
        if (
            bounds_deltas(box, oracle.measures.bounds)
            != captured[f"{mode}_signed_bounds_deltas"]
        ):
            raise ValueError(f"{stem}: {mode} signed bounds deltas changed")
    if tight.deltas.bounds > BOUNDS_ABS:
        raise ValueError(f"{stem}: tight bounds exceed the absolute limit")

    residuals = [
        quantity
        for quantity, limit in LIMITS.items()
        if getattr(tight.deltas, quantity) > limit
    ]
    solids = 1 if measures.shells == 1 else measures.solids  # Gym's solid count
    if solids != oracle.measures.solids:
        residuals.append("solids")
    return {
        "stem": stem,
        "family": captured["family"],
        "licence": captured["archived"]["licence"],
        "source": captured["archived"]["source"],
        "program_sha256": oracle.program_sha256,
        "native_sha256": captured["native_sha256"],
        "full": captured["full"],
        "archived": {
            "deltas": archived.deltas.model_dump(),
            "verdict": archived.verdict.model_dump(mode="json"),
        },
        "oracle_measures": oracle.measures.model_dump(mode="json"),
        "oracle_step_sha256": oracle.step_sha256,
        "oracle_versions": oracle.versions.model_dump(),
        "arris_measures": captured["measures"],
        "arris_versions": ordinary.versions.model_dump(),
        "ordinary": {
            "outcome": ordinary.outcome.value,
            "deltas": ordinary.deltas.model_dump(),
            "signed_bounds_deltas": captured["ordinary_signed_bounds_deltas"],
        },
        "tight": {
            "outcome": tight.outcome.value,
            "deltas": tight.deltas.model_dump(),
            "bounds": captured["tight_bounds"],
            "signed_bounds_deltas": captured["tight_signed_bounds_deltas"],
            "residuals": residuals,
        },
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--capture", type=Path, required=True)
    parser.add_argument("--arris-sha", required=True, help="source commit of the wheel")
    parser.add_argument("--wheel", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    measurements = (args.capture / "measurements.json").read_bytes()
    capture = json.loads(measurements)
    stems = sorted(capture["rows"])
    slice_bytes = "".join(f"{stem}\n" for stem in stems).encode("utf-8")
    if (
        capture["failures"]
        or hashlib.sha256(slice_bytes).hexdigest() != SLICE_SHA
        or Counter(row["family"] for row in capture["rows"].values()) != FAMILIES
    ):
        raise ValueError("the capture must pass for the entire pinned slice")

    rows = [
        report_row(
            stem, capture["rows"][stem], args.capture / "native" / f"{stem}.arris"
        )
        for stem in stems
    ]
    provenance = {
        **capture["provenance"],
        "arris_revision": args.arris_sha,
        "wheel_sha256": hashlib.sha256(args.wheel.read_bytes()).hexdigest(),
    }
    summary = {
        mode: dict(Counter(row[mode]["outcome"] for row in rows))
        for mode in ("ordinary", "tight")
    }
    summary["archived"] = dict(
        Counter(row["archived"]["verdict"]["disagreement"] for row in rows)
    )
    summary["full_passes"] = len(rows)
    summary["families"] = dict(Counter(row["family"] for row in rows))
    summary["residuals"] = dict(
        Counter(quantity for row in rows for quantity in row["tight"]["residuals"])
    )
    delta, stem, side = max(
        (abs(delta), row["stem"], side)
        for row in rows
        for side, delta in row["tight"]["signed_bounds_deltas"].items()
    )
    summary["worst_tight_side"] = {"abs_delta": delta, "stem": stem, "side": side}
    header = {"provenance": provenance, "limits": LIMITS, "summary": summary}
    # One line per stem keeps the machine-readable report diffable.
    prefix = json.dumps(header, sort_keys=True, indent=2, allow_nan=False).removesuffix(
        "\n}"
    )
    lines = [json.dumps(row, sort_keys=True, allow_nan=False) for row in rows]
    args.out.write_text(
        prefix + ',\n  "rows": [\n    ' + ",\n    ".join(lines) + "\n  ]\n}\n"
    )


if __name__ == "__main__":
    main()
