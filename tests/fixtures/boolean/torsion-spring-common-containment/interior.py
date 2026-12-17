"""Reproduce the two original-solid classifications alongside OCCT's common."""

import json
import sys
from pathlib import Path

from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeVertex
from OCP.BRepClass3d import BRepClass3d_SolidClassifier
from OCP.BRepExtrema import BRepExtrema_DistShapeShape
from OCP.TopAbs import TopAbs_FACE, TopAbs_IN
from OCP.gp import gp_Pnt

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "regression" / "torsion-spring-interference"))
from occt_oracle import entities, measure, read_solids

# Centroids of the baseline common exports, used only as query points.
CASES = {
    "014759": (
        "0619fdf160e14ff34cfb7c6730e3b8157b01822f3a9485bafb587226381b1ba4",
        (13.493103395977492, 0.05827095316319044, 130.96998686318716),
    ),
    "004860": (
        "c76dff694f26569c2a4a7ae328934f77228ff13f129ce0f53c42d15ea157fee9",
        (5.1686530882706085, 0.06294473972405737, 15.489983094112342),
    ),
}


def oracle(path):
    digest, xyz = CASES[path.name.split("_")[2]]
    result = measure(path, digest)
    point = gp_Pnt(*xyz)
    vertex = BRepBuilderAPI_MakeVertex(point).Vertex()
    tolerance = 1e-7
    checks = []
    for solid in read_solids(path, digest):
        state = BRepClass3d_SolidClassifier(solid, point, tolerance).State()
        distances = [
            BRepExtrema_DistShapeShape(vertex, face)
            for face in entities(solid, TopAbs_FACE)
        ]
        if state != TopAbs_IN or not all(d.IsDone() for d in distances):
            raise ValueError("unconfirmed interior")
        clearance = min(d.Value() for d in distances)
        if clearance <= tolerance:
            raise ValueError("point within tolerance of boundary")
        checks.append({"state": state.name, "min_face_distance_mm": clearance})
    return dict(result, point_mm=xyz, tolerance_mm=tolerance, classifications=checks)


if __name__ == "__main__":
    print(json.dumps(oracle(Path(sys.argv[1])), indent=2))
