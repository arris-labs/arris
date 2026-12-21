"""Rebuild from the repository root with PYTHONPATH=tools/oracle tools/oracle/.venv/bin/python tests/fixtures/query/cylinder-trim-images/measures.py."""

import json
import math
from pathlib import Path

from OCP.BRepAlgoAPI import BRepAlgoAPI_Fuse
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCylinder
from OCP.gp import gp_Ax2, gp_Dir, gp_Pnt

from oracle import occt_version
from oracle.measure import measure


def cylinder(x=0, y=0, radius=2, height=3):
    axis = gp_Ax2(gp_Pnt(x, y, 0), gp_Dir(0, 0, 1))
    return BRepPrimAPI_MakeCylinder(axis, radius, height).Shape()


# The same unpartitioned solid measures all six equivalent builds.
shapes = {
    "standard": cylinder(),
    "short": cylinder(height=2),
    "shift": cylinder(1, -2),
    "next": cylinder(radius=math.nextafter(2.0, math.inf)),
    "extra": BRepAlgoAPI_Fuse(cylinder(), cylinder(8, radius=1)).Shape(),
}
results = {"occt": occt_version()}
for name, shape in shapes.items():
    record = measure(shape, [], 0.0)
    results[name] = {key: record[key] for key in ("volume", "area", "centroid", "counts")}
Path(__file__).with_suffix(".json").write_text(json.dumps(results, indent=2) + "\n")
