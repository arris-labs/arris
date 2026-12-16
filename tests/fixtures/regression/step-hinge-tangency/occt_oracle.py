#!/usr/bin/env python3
"""Measure the exact frozen STEP pairs with Open CASCADE."""

import hashlib
import json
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

STEP_SHA = {
    "end": "45b04b77763fa0ce0a8e8adf3bb0d0321b71f587b2d376b2c077e5caf473ce71",
    "middle": "d0f7ac538e1c0664d9082539b231987ce6a31e6f7796e9fb615fa503ebbd6b8c",
}


def entities(shape, kind):
    explorer = TopExp_Explorer(shape, kind)
    unique = []
    while explorer.More():
        current = explorer.Current()
        if not any(item.IsSame(current) for item in unique):
            unique.append(current)
        explorer.Next()
    return unique


def measure(path):
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    if digest != STEP_SHA[path.stem]:
        raise ValueError(f"{path}: unexpected STEP SHA-256 {digest}")
    reader = STEPControl_Reader()
    if reader.ReadFile(str(path)) != IFSelect_RetDone or not reader.TransferRoots():
        raise ValueError(f"{path}: could not transfer the STEP roots")
    a, b = entities(reader.OneShape(), TopAbs_SOLID)
    if not all(BRepCheck_Analyzer(solid).IsValid() for solid in (a, b)):
        raise ValueError(f"{path}: OCCT rejected a solid")

    distance = BRepExtrema_DistShapeShape(a, b)
    common = BRepAlgoAPI_Common(a, b)
    section = BRepAlgoAPI_Section(a, b)
    if not all(operation.IsDone() for operation in (distance, common, section)):
        raise ValueError(f"{path}: an OCCT operation did not complete")

    properties = GProp_GProps()
    BRepGProp.VolumeProperties_s(common.Shape(), properties)
    lengths = []
    for edge in entities(section.Shape(), TopAbs_EDGE):
        edge_properties = GProp_GProps()
        BRepGProp.LinearProperties_s(edge, edge_properties)
        lengths.append(edge_properties.Mass())
    return {
        "step_sha256": digest,
        "valid_solids": 2,
        "distance_mm": distance.Value(),
        "distance_witnesses_mm": [
            [distance.PointOnShape1(i).Coord(), distance.PointOnShape2(i).Coord()]
            for i in range(1, distance.NbSolution() + 1)
        ],
        "common_volume_mm3": properties.Mass(),
        "common_solid_count": len(entities(common.Shape(), TopAbs_SOLID)),
        "section_face_count": len(entities(section.Shape(), TopAbs_FACE)),
        "section_vertex_count": len(entities(section.Shape(), TopAbs_VERTEX)),
        "section_edge_lengths_mm": sorted(lengths),
    }


if __name__ == "__main__":
    directory = Path(__file__).resolve().parent
    print(json.dumps({
        "ocp_version": OCP.__version__,
        "end": measure(directory.parents[1] / "query" / directory.name / "end.step"),
        "middle": measure(directory.parents[1] / "query" / directory.name / "middle.step"),
    }, indent=2))
