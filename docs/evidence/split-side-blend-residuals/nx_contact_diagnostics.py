"""Measure residuals when a split cap is stored as several coplanar faces."""
import json
import math
import sys
from pathlib import Path

import arris_split_rim_diagnostics as diagnostics

nx = diagnostics.distill


def supports(part, body, plane_normal, wall_radius):
    """Match the two untrimmed supports and verify repeated faces agree."""
    units = nx.mm_per_unit(part)
    wall_radius *= diagnostics.SCALE / units
    surfaces = [surface for face in body.GetFaces() if (surface := nx.support(face))]
    planes = [s for s in surfaces if s["type"] == "plane"
              and abs(nx.dot(s["normal"], plane_normal)) > 1 - 1e-10]
    walls = [s for s in surfaces if s["type"] == "cylinder"
             and math.isclose(s["radius"], wall_radius, rel_tol=1e-9)]
    plane = planes[0]
    wall = walls[0]
    linear = 1e-7 * diagnostics.SCALE / units
    assert all(nx.distance(plane, peer["point"]) <= linear for peer in planes)
    assert all(abs(nx.dot(wall["axis"], peer["axis"])) > 1 - 1e-10 and
               nx.norm(nx.cross(nx.sub(wall["point"], peer["point"]), wall["axis"])) <= linear
               for peer in walls)
    return plane, wall


if __name__ == "__main__":
    diagnostics.original_supports = supports
    case, journal_sha = Path(sys.argv[1]), sys.argv[2]
    record = nx.guarded(diagnostics.run, nx.header(journal_sha), case, journal_sha)
    (case / "nx.json").write_text(json.dumps(record, indent=2))
    print(record["verdict"], record["why"], record.get("ball_residual"))
