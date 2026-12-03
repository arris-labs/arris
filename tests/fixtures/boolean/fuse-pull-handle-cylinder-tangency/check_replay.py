"""Prepare and verify the pinned BenchCAD pull-handle replay."""

import gzip
import json
import subprocess
import sys
from collections import Counter
from hashlib import sha256
from pathlib import Path
from types import SimpleNamespace

GYM = "fe5a8446823e3e9d144b012dd5b1fc7a4d59708e"
BENCHCAD = "5919f578ab09ec283603a082fab07c7639ab56eb"
SLICE_SHA = "3ef6d24b5c189988fbb0e2a9b6e58c01b80ff03137c43a7c22727e776ef4cf0a"
ORACLE_ARCHIVE_SHA = "dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d"
FIDELITY_ARCHIVE_SHA = (
    "1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620"
)
ORACLE_SHA = "00b3eca7294255dcd29f4703b24b7a415d088abe94424c6d4efab3b559f62696"
PREFIX = "pull_handle_005424_s20260505"


def pinned_slice(root):
    archive = (root / "oracle.jsonl.gz").read_bytes()
    assert sha256(archive).hexdigest() == ORACLE_ARCHIVE_SHA
    rows = (json.loads(line) for line in gzip.decompress(archive).splitlines())
    stems = sorted(
        row["stem"] for row in rows if row["stem"].startswith("pull_handle_")
    )
    data = "".join(stem + "\n" for stem in stems).encode()
    assert len(set(stems)) == len(stems) == 176
    assert sha256(data).hexdigest() == SLICE_SHA
    return data


def check_native(root, programs):
    import arris
    from arris_gym import Sandbox

    native_dir = root / "native"
    native_dir.mkdir(exist_ok=True)
    by_name = {}
    with Sandbox() as sandbox:
        builds = sandbox.run_many(
            (p.text for p in programs), dialect="cq", timeout=30, workers=4
        )
    for program, result in zip(programs, builds, strict=True):
        row = {
            "program_sha256": result.program_sha256,
            "status": result.status.value,
            "message": result.message,
        }
        by_name[program.stem] = row
        if result.body is None:
            continue
        data = result.body.data
        assert sha256(data).hexdigest() == result.body.sha256, program.stem
        (native_dir / f"{program.stem}.arris").write_bytes(data)
        model = arris.Model()
        body = model.read_body(data).body
        report = model.check(body, "full")
        mass = model.mass_properties(body)
        measurement = dict(
            volume=mass.volume,
            area=mass.area,
            centroid=mass.centroid,
            bounds=model.bounds(body),
        )
        row.update(
            sha256=result.body.sha256,
            full_ok=report.ok,
            violations=[(v.code, repr(v.entity)) for v in report.violations],
            unchecked=[(v.code, repr(v.entity)) for v in report.unchecked],
            topology=None
            if report.euler is None
            else {
                field: getattr(report.euler, field)
                for field in ("vertices", "edges", "faces", "loops", "shells", "genus")
            },
            measures=measurement,
            worker_measures=result.measures.model_dump(),
        )
    (root / "pull-handle-native.json").write_text(
        json.dumps(by_name, indent=2, sort_keys=True) + "\n"
    )
    return by_name


def check_replay(root):
    import arris
    from analytic_handle import measure
    from arris_gym.fidelity._agreement import figures_agree, measure_deltas
    from arris_gym.fidelity._table import FidelityTable
    from cq_corpus import _read_replay, load

    assert (
        subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip() == GYM
    )
    slice_data = (root / "slice.txt").read_bytes()
    assert slice_data == pinned_slice(root)
    selected = set(slice_data.decode().splitlines())
    fidelity_archive = (root / "fidelity.json.gz").read_bytes()
    assert sha256(fidelity_archive).hexdigest() == FIDELITY_ARCHIVE_SHA
    baseline = {
        entry["name"]: entry["row"]
        for entry in json.loads(gzip.decompress(fidelity_archive))["entries"]
        if entry["name"] in selected
    }
    oracle_text = gzip.decompress((root / "out/oracle.jsonl.gz").read_bytes())
    assert sha256(oracle_text).hexdigest() == ORACLE_SHA
    table = FidelityTable.from_json(
        gzip.decompress((root / "out/fidelity.json.gz").read_bytes()).decode()
    )
    candidate = {
        entry.name: entry.row.model_dump(mode="json") for entry in table.entries
    }
    all_programs, _, licence, revision = load("benchcad")
    assert revision == BENCHCAD, revision
    programs = [p for p in all_programs if p.stem in selected]
    oracle = _read_replay(root / "oracle.jsonl.gz", programs, licence, revision)
    assert baseline.keys() == candidate.keys() == oracle.keys() == selected

    approved = json.loads(
        Path(__file__).with_name("analytic-references.json").read_text()
    )
    assert len(approved) == 27 and approved.keys() <= selected
    references = {}
    for program in programs:
        name = program.stem
        row, pinned = candidate[name], oracle[name]
        assert (
            row["program_sha256"]
            == baseline[name]["program_sha256"]
            == pinned.program_sha256
        ), name
        assert row["versions"]["arris"] == arris.__version__, name
        assert row["oracle_status"] == pinned.status.value == "ok", name
        if name in approved:
            assert approved[name] == pinned.program_sha256, name
            assert row["outcome"] == "unclassified", (name, row["outcome"])
            analytic = measure(program.text)
            assert not figures_agree(pinned.measures, analytic), name
            references[name] = analytic
        else:
            assert row["outcome"] == "agree", (name, row["outcome"])
            references[name] = pinned.measures

    native = check_native(root, programs)
    failed = []
    for name in sorted(selected):
        row, rebuilt, pinned = candidate[name], native[name], oracle[name]
        assert rebuilt["program_sha256"] == pinned.program_sha256, name
        assert row["status"] == rebuilt["status"], (name, row["status"], rebuilt)
        if rebuilt["status"] == "ok":
            worker = SimpleNamespace(**rebuilt["worker_measures"])
            measurement = SimpleNamespace(**rebuilt["measures"])
            assert (
                measure_deltas(worker, pinned.measures).model_dump() == row["deltas"]
            ), name
            native_ok = (
                rebuilt["full_ok"]
                and not rebuilt["violations"]
                and not rebuilt["unchecked"]
                and rebuilt["topology"] is not None
            )
            if (
                native_ok
                and worker.solids == pinned.measures.solids
                and figures_agree(measurement, references[name])
            ):
                continue
        failed.append(name)

    print("Candidate fidelity digest:", table.digest)
    print(
        "Candidate verdicts:",
        Counter((row["status"], row["outcome"]) for row in candidate.values()),
    )
    print(
        "Native Full passes:",
        sum(
            row["full_ok"]
            and not row["violations"]
            and not row["unchecked"]
            and row["topology"] is not None
            for row in native.values()
            if "full_ok" in row
        ),
    )
    print("Named prefix:", native[PREFIX])
    if failed:
        print(f"{len(failed)} rows fall short of acceptance", file=sys.stderr)
        return 1
    print(
        f"{len(selected) - len(approved)} frozen and {len(approved)} analytic references pass"
    )
    return 0


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--prepare":
        root = Path(sys.argv[2])
        (root / "slice.txt").write_bytes(pinned_slice(root))
    elif len(sys.argv) == 2:
        raise SystemExit(check_replay(Path(sys.argv[1])))
    else:
        raise SystemExit(f"Usage: {sys.argv[0]} [--prepare] REPLAY_DIR")
