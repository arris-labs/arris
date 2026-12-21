"""Run from the repository root with PYTHONPATH=tools/oracle tools/oracle/.venv/bin/python."""

import json
import math
from pathlib import Path

from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCylinder
from OCP.gp import gp_Ax2, gp_Dir, gp_Pnt

from oracle import occt_version
from oracle.measure import classify, measure


def plate(centers):
    shape = BRepPrimAPI_MakeBox(gp_Pnt(-10, -10, -1), 20, 20, 2).Shape()
    for x in centers:
        axis = gp_Ax2(gp_Pnt(x, 0, -2), gp_Dir(0, 0, 1))
        tool = BRepPrimAPI_MakeCylinder(axis, 1, 4).Shape()
        cut = BRepAlgoAPI_Cut(shape, tool)
        assert cut.IsDone()
        shape = cut.Shape()
    return shape


cases = {
    "arris-bore-cap-trim-center": (4.001,),
    "adjacent": (math.nextafter(4.001, math.inf),),
    "plate-4001": (-4.001, 4.001),
    "plate-4002": (-4.002, 4.002),
    "plate-split-bore": (-4.001, 4.001),
    "reverse": (4.001, -4.001),
}
results = {"occt": occt_version()}
for name, centers in cases.items():
    shape = plate(centers)
    record = measure(shape, [], 0.0)
    probes = [[0, 0, 0], *[[x, 0, 0] for x in centers], [10, 0, 0], [0, 0, 2]]
    results[name] = {key: record[key] for key in ("volume", "area", "centroid", "counts")}
    results[name]["probes"] = [[point, classify(shape, point, 1e-7)] for point in probes]
Path(__file__).with_suffix(".json").write_text(json.dumps(results, indent=2) + "\n")
