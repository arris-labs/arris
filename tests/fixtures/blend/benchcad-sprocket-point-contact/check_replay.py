"""Verify the 42-row replay in the locked arris-gym checkout."""

from collections import Counter
import gzip
import json
from pathlib import Path
import sys
from types import SimpleNamespace

import arris
from arris_gym import Sandbox
from arris_gym.fidelity._agreement import _judged, figures_agree, measure_deltas
from cq_corpus import _read_replay, load

from analytic_sprocket import CENTROID, SOURCE_SHA256, integrate

SPROCKET = "double_simplex_sprocket_006913_s20260505"
IBEAM = "i_beam_010860_s20260505"
# C14 independent references. Each collar gives the single nonzero
# centroid coordinate and the corresponding half-height bounds axis.
COLLARS = {
    # stem number: (radius, half-height, axis, signed center, volume, area)
    "001810": (20.84, 7.41, 2, -0.016979817362417653, 12351.796059596294, 4766.452840915783),
    "003754": (15.8, 6.915, 0, -0.018500409945629955, 7297.403058226967, 3070.3469292764707),
    "013346": (21.765, 7.74, 1, 0.015453013488860357, 13985.116297780622, 5071.837337379009),
    "016133": (12.885, 5.52, 0, -0.01874379946119095, 3843.003704982203, 2044.8872907060497),
    "017017": (60.83, 10.86, 0, -0.02358819540123586, 123392.61821096741, 25314.620593181466),
    "017799": (47.905, 10.78, 2, -0.036896616121362795, 94374.83184323396, 19221.243655241567),
    "018706": (19.225, 7.69, 1, 0.07175640390602685, 10777.87048801575, 4323.847987888296),
}


def read_fidelity(path):
    with gzip.open(path, "rt") as file:
        return {entry["name"]: entry["row"] for entry in json.load(file)["entries"]}


def read_oracle(path, selected):
    with gzip.open(path, "rt") as file:
        rows = (json.loads(line) for line in file)
        return {row["stem"]: row for row in rows if row["stem"] in selected}


def compare(measurement, reference):
    return dict(zip(("volume", "area", "centroid", "bounds"),
                    _judged(measurement, reference), strict=True))


def main(root):
    selected = set((root / "slice.txt").read_text().splitlines())
    baseline = read_fidelity(root / "fidelity.json.gz")
    candidate = read_fidelity(root / "out/fidelity.json.gz")
    all_programs, _, licence, revision = load("benchcad")
    programs = [p for p in all_programs if p.stem in selected]
    oracle = _read_replay(root / "oracle.jsonl.gz", programs, licence, revision)
    assert len(programs) == 42 and candidate.keys() == oracle.keys() == selected
    assert revision == "5919f578ab09ec283603a082fab07c7639ab56eb", revision
    assert read_oracle(root / "out/oracle.jsonl.gz", selected) == read_oracle(
        root / "oracle.jsonl.gz", selected
    )
    native_dir = root / "native"
    native_dir.mkdir(exist_ok=True)
    with Sandbox() as sandbox:
        builds = sandbox.run_many(
            (p.text for p in programs), dialect="cq", timeout=240, workers=4
        )

    native = {}
    for program, result in zip(programs, builds, strict=True):
        name = program.stem
        row, pinned = candidate[name], oracle[name]
        assert result.status.value == "ok" and result.body is not None, (name, result.message)
        assert (
            result.program_sha256 == row["program_sha256"] ==
            baseline[name]["program_sha256"] == pinned.program_sha256
        ), name
        assert row["versions"]["arris"] == arris.__version__ and row["oracle_status"] == "ok", name
        is_collar = name.startswith("shaft_collar_")
        expected_outcome = "unclassified" if is_collar or name in (SPROCKET, IBEAM) else "agree"
        assert (row["status"], row["outcome"]) == ("ok", expected_outcome), (name, row)
        assert measure_deltas(result.measures, pinned.measures).model_dump() == row["deltas"], name
        assert result.measures.solids == pinned.measures.solids, name

        model = arris.Model()
        body = model.read_body(result.body.data).body
        report = model.check(body, "full")
        assert report.ok and not report.violations and not report.unchecked and report.euler, (name, report)
        topology = {
            field: getattr(report.euler, field)
            for field in ("vertices", "edges", "faces", "loops", "shells", "genus")
        }
        mass = model.mass_properties(body)
        measurement = SimpleNamespace(
            volume=mass.volume, area=mass.area, centroid=mass.centroid, bounds=model.bounds(body)
        )
        reference = pinned.measures
        if is_collar:
            radius, height, axis, center, volume, skin = COLLARS[name.split("_")[2]]
            hi = tuple(height if i == axis else radius for i in range(3))
            measurement.bounds = model.tight_bounds(body)
            reference = SimpleNamespace(
                volume=volume, area=skin,
                centroid=tuple(center if i == axis else 0.0 for i in range(3)),
                bounds=(tuple(-value for value in hi), hi),
            )
        elif name == IBEAM:
            reference = SimpleNamespace(
                volume=4206101.175169931, area=reference.area,
                centroid=reference.centroid, bounds=reference.bounds,
            )
        elif name == SPROCKET:
            source = program.text.encode()
            assert result.program_sha256 == SOURCE_SHA256
            assert (reference.volume, reference.area, reference.faces) == (
                48936.358448752086, 15511.632133944937, 1518
            )
            volume, area = map(float, integrate(source)["whole"])
            (root / "sprocket.py").write_bytes(source)
            (root / "sprocket.step").write_text(model.write_step([body]))
            reference = SimpleNamespace(
                volume=volume, area=area, centroid=CENTROID, bounds=reference.bounds,
            )

        (native_dir / f"{name}.arris").write_bytes(result.body.data)
        native[name] = {
            "status": row["status"], "outcome": row["outcome"],
            "violations": len(report.violations), "unchecked": len(report.unchecked),
            "solids": result.measures.solids, "sha256": result.body.sha256,
            "topology": topology, "pinned_deltas": row["deltas"],
            "measures": vars(measurement), "acceptance_deltas": compare(measurement, reference),
            "accepted": figures_agree(measurement, reference),
        }

    (root / "benchcad-native.json").write_text(json.dumps(native, indent=2, sort_keys=True) + "\n")
    print(f"{len(native)} Full native rechecks, with zero violations and zero unchecked rows")
    print(Counter((row["status"], row["outcome"]) for row in native.values()))
    print("Sprocket pinned measures:", oracle[SPROCKET].measures)
    print("Sprocket native report:", native[SPROCKET])
    failed = {name: row["acceptance_deltas"] for name, row in native.items() if not row["accepted"]}
    assert not failed, failed


if __name__ == "__main__":
    main(Path(sys.argv[1]))
