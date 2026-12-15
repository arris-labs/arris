"""Write the exact Arris replay reports and validate their pinned outcomes."""

import argparse
import hashlib
import json
from pathlib import Path
import xml.etree.ElementTree as ET

from cylinder_bounds import enclose

CASES = (
    ("dec04-1-3", "15817143710", 1, 3, "negative", "s16", "f118 (NURBS)", "f119 (NURBS)",
     "f8 (NURBS)", "f9 (NURBS)", "e244", "CrowdedSingularity", None),
    ("dec04-3-100", "15817143710", 3, 100, "negative", "s15", "f83 (NURBS)", "f84 (NURBS)",
     "f4 (NURBS)", "f5 (NURBS)", "e150", "CrowdedSingularity", None),
    ("dec05-0-135", "15936145594", 0, 135, "positive", "s13", "f69 (cylinder)", "f70 (NURBS)",
     "f10 (cylinder)", "f11 (NURBS)", "e120", "TubeCircle", "TubeCircle"),
    ("dec05-2-131", "15936145594", 2, 131, "negative", "s17", "f69 (NURBS)", "f70 (NURBS)",
     "f4 (NURBS)", "f5 (NURBS)", "e98", "Unsupported", "Unsupported"),
)
CLEAN = ["live Full", "native read-back Full"]
FILES = ["model.arris", "negative.arris", "positive.arris", "result.arris", "provenance.txt"]


def report(directory):
    data = json.loads((directory / "arris.json").read_text())
    data["full"] = {
        name: (directory / f"{name}.txt").read_text().splitlines()
        for name in ("positive", "negative", "result")
    }
    assert data["full"]["positive"] == data["full"]["negative"] == CLEAN, directory
    assert data["blend"]["audit"] == "Ok(())", directory
    return data


def matches_draw(log, line):
    return line in log.splitlines()


def normalized_minimum(text):
    case = text.split("minimal failing input: ", 1)[1].split("replay the chunk alone", 1)[0]
    return " ".join(case.split())


def collect(inputs, captures, fixtures, resolved):
    for (draw, artifact, shard, chunk, side, shell, a, b, na, nb, seam, old_fault,
         new_fault) in CASES:
        property_line = (
            f"property failed in shard {shard} of 4, chunk {chunk}: "
            f"fillet of the {side} side: not clean at Full"
        )
        live = f"S5? {shell}: {a} against {b} is not decided"
        native = f"S5? s0: {na} against {nb} is not decided"
        junit = ET.parse(inputs / f"{artifact}.xml")
        archived, = [
            message for item in junit.iter("testcase")
            if property_line in (message := item.findtext("system-err", ""))
        ]
        chunk_log = (captures / "historical-chunks" / f"{draw}.log").read_text()
        assert matches_draw(archived, live), draw
        assert matches_draw(chunk_log, "    " + live), draw
        assert property_line in chunk_log, draw
        assert normalized_minimum(archived) == normalized_minimum(chunk_log), draw

        history_path, start_path, current_path = [
            captures / version / draw for version in ("historical", "start", "current")
        ]
        historical, start, current = [report(path) for path in (history_path, start_path, current_path)]
        assert start["full"] == current["full"], draw
        assert start["blend"]["section"] == current["blend"]["section"], draw
        undecided = ["live Full", live, "native read-back Full", native]
        assert historical["full"]["result"] == undecided, draw
        assert start["full"]["result"] == (undecided if new_fault else CLEAN), draw
        for data, fault in [(historical, old_fault), (start, new_fault)]:
            section = data["blend"]["section"]
            if fault:
                assert fault in section["outcome"]["error"], draw
            else:
                assert section["outcome"] == {"branches": 0, "isocurves": 1, "points": 0}, draw
            boundary = [
                [(use["edge"], use["orientation"]) for loop in face["coedges"] for use in loop]
                for face in section["trims"]
            ]
            common = {(left, right) for left, left_use in boundary[0]
                      for right, right_use in boundary[1] if left == right and left_use != right_use}
            assert common == {(seam, seam)}, draw
        hashes = {}
        for file in FILES:
            a = (history_path / file).read_bytes()
            assert a == (start_path / file).read_bytes() == (current_path / file).read_bytes(), (draw, file)
            hashes[file] = hashlib.sha256(a).hexdigest()
        fixture, = fixtures.glob(f"*/split-side-{draw}")
        data = {
            "historical_f13c1f85": historical,
            "start_1d63e910": start,
            "current_13e17fee": {
                "change": current["blend"]["change"],
                "centroid": current["blend"]["result"]["centroid"],
            },
            "identical_capture_sha256": hashes,
        }
        if resolved is not None:
            path = resolved / draw
            after = report(path)
            assert after["full"]["result"] == CLEAN, draw
            assert after["blend"] == current["blend"], draw
            for file, digest in hashes.items():
                assert hashlib.sha256((path / file).read_bytes()).hexdigest() == digest, (draw, file)
            data["resolved"] = {
                "full": after["full"],
                "section": after["blend"]["section"]["outcome"],
            }
            if draw == "dec05-0-135":
                seam_use, = [use for loop in after["blend"]["section"]["trims"][0]["coedges"]
                             for use in loop if use["edge"] == seam]
                cylinder = json.loads((path / "cylinder.json").read_text())
                data["resolved"]["enclosure"] = enclose(cylinder, seam_use)
            else:
                nurbs = json.loads((path / "nurbs_seam.json").read_text())
                assert nurbs["section"] == {"branches": 0, "isocurves": 1, "points": 0}, draw
                assert nurbs["arc"]["id"] == seam, draw
                seam_use, = [use for loop in after["blend"]["section"]["trims"][0]["coedges"]
                             for use in loop if use["edge"] == seam]
                assert max(
                    nurbs["arc"]["trace_to_edge_max"], nurbs["arc"]["edge_to_trace_max"]
                ) <= seam_use["tolerance"], draw
                flush = nurbs["discarded_flush_sample"]
                if draw == "dec05-2-131":
                    left, right = flush["trim_v"]
                    assert flush["left_patch"][1][1] < left[0], draw
                    assert flush["right_projection_v"][0] > right[1], draw
                    assert flush["max_distance"] <= seam_use["tolerance"], draw
                else:
                    assert flush is None, draw
                data["resolved"]["nurbs_seam"] = nurbs
        (fixture / "arris.json").write_text(json.dumps(data, indent=2) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("inputs", type=Path)
    parser.add_argument("captures", type=Path)
    parser.add_argument("fixtures", type=Path)
    parser.add_argument("--resolved", type=Path)
    args = parser.parse_args()
    collect(args.inputs, args.captures, args.fixtures, args.resolved)
