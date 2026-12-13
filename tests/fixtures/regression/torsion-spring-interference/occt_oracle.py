#!/usr/bin/env python3
"""Measure a frozen torsion spring STEP pair with Open CASCADE."""

import argparse
import gzip
import hashlib
import json
import tempfile
from pathlib import Path

import OCP
from OCP.BRepAlgoAPI import BRepAlgoAPI_Common, BRepAlgoAPI_Section
from OCP.BRepCheck import BRepCheck_Analyzer
from OCP.BRepExtrema import BRepExtrema_DistShapeShape
from OCP.BRepGProp import BRepGProp
from OCP.GProp import GProp_GProps
from OCP.IFSelect import IFSelect_RetDone
from OCP.STEPControl import STEPControl_Reader
from OCP.TopAbs import TopAbs_EDGE, TopAbs_FACE, TopAbs_SOLID, TopAbs_VERTEX
from OCP.TopExp import TopExp_Explorer

STEP_SHA = "d67b0b0d789b731f52754406b4fe2f441c96d5403b26a8dc528ce5c75d50c06d"
KINDS = (TopAbs_SOLID, TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX)


def entities(shape, kind):
    explorer = TopExp_Explorer(shape, kind)
    unique = []
    while explorer.More():
        current = explorer.Current()
        if not any(item.IsSame(current) for item in unique):
            unique.append(current)
        explorer.Next()
    return unique


def read_solids(archive, expected_sha):
    step = gzip.decompress(archive.read_bytes())
    if hashlib.sha256(step).hexdigest() != expected_sha:
        raise ValueError("unexpected STEP SHA-256")
    with tempfile.TemporaryDirectory() as directory:
        path = Path(directory) / "spring.step"
        path.write_bytes(step)
        reader = STEPControl_Reader()
        if reader.ReadFile(str(path)) != IFSelect_RetDone or not reader.TransferRoots():
            raise ValueError("could not transfer the STEP roots")
        return entities(reader.OneShape(), TopAbs_SOLID)


def counts(shape):
    return dict(zip(
        ("solids", "faces", "edges", "vertices"),
        (len(entities(shape, kind)) for kind in KINDS),
        strict=True,
    ))


def measure(archive, expected_sha=STEP_SHA):
    a, b = read_solids(archive, expected_sha)
    if not all(BRepCheck_Analyzer(solid).IsValid() for solid in (a, b)):
        raise ValueError("OCCT rejected a solid")

    distance = BRepExtrema_DistShapeShape(a, b)
    common = BRepAlgoAPI_Common(a, b)
    section = BRepAlgoAPI_Section(a, b)
    if not all(operation.IsDone() for operation in (distance, common, section)):
        raise ValueError("an OCCT operation did not complete")

    properties = GProp_GProps()
    BRepGProp.VolumeProperties_s(common.Shape(), properties)
    volume = properties.Mass()
    lengths = []
    for edge in entities(section.Shape(), TopAbs_EDGE):
        BRepGProp.LinearProperties_s(edge, properties)
        lengths.append(properties.Mass())

    return {
        "ocp_version": OCP.__version__,
        "step_sha256": expected_sha,
        "valid_solids": 2,
        "distance_mm": distance.Value(),
        "distance_witnesses_mm": [
            [distance.PointOnShape1(i).Coord(), distance.PointOnShape2(i).Coord()]
            for i in range(1, distance.NbSolution() + 1)
        ],
        "common_volume_mm3": volume,
        "common_counts": counts(common.Shape()),
        "section_counts": counts(section.Shape()),
        "section_edge_lengths_mm": sorted(lengths),
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--step-sha256", default=STEP_SHA)
    args = parser.parse_args()
    print(json.dumps(measure(args.archive, args.step_sha256), indent=2))
