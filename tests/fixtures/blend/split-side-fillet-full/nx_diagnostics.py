"""Sample both original supports on each native NX blend face before export."""

import json
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import distill


SCALE = 100


def original_supports(part, body, plane_normal, wall_radius):
    """Select the plane and cylinder from the imported operand's native faces."""
    wall_radius *= SCALE / distill.mm_per_unit(part)
    supports = [surface for face in body.GetFaces() if (surface := distill.support(face))]
    (plane,) = [surface for surface in supports if surface["type"] == "plane"
                and abs(distill.dot(surface["normal"], plane_normal)) > 1 - 1e-10]
    (wall,) = [surface for surface in supports if surface["type"] == "cylinder"
               and math.isclose(surface["radius"], wall_radius, rel_tol=1e-9)]
    return plane, wall


def residuals(part, feature, radius, grid, supports):
    """Measure the native blend's ball centres against the original supports."""
    units = distill.mm_per_unit(part)
    radius /= units
    result = []
    for face in feature.GetFaces():
        u_min, u_max, v_min, v_max = distill.uf.Modeling.AskFaceUvMinmax(face.Tag)
        distances = []
        for i in range(grid):
            u = u_min + (u_max - u_min) * (i + 0.5) / grid
            for j in range(grid):
                v = v_min + (v_max - v_min) * (j + 0.5) / grid
                point, _, _, _, _, normal, _ = distill.uf.Modeling.AskFaceProps(face.Tag, [u, v])
                if distill.uf.Modeling.AskPointContainment(point, face.Tag) == 2:
                    continue
                candidates = []
                for sign in (-1, 1):
                    centre = [p + sign * radius * n for p, n in zip(point, normal)]
                    candidates.append(tuple(abs(distill.distance(surface, centre) - radius)
                                            for surface in supports))
                distances.append(min(candidates, key=max))
        result.append({
            "surface": str(face.SolidFaceType).rsplit(".", 1)[-1],
            "samples": len(distances),
            "split_plane_max": max(cap for cap, _ in distances) * units / SCALE,
            "wall_max": max(wall for _, wall in distances) * units / SCALE,
        })
    if not result:
        raise ValueError("NX blend feature has no faces")
    return {"grid": grid, "faces": result}


def run(case, journal_sha):
    job = json.loads((case / "job.json").read_text())
    config = job["split_rim_supports"]
    record = distill.header(journal_sha)
    part = distill.open_part(str(case / "imported.prt"))
    try:
        (operand,) = distill.solids(part)
        supports = original_supports(part, operand, config["split_plane_normal"], config["wall_radius"])
        matches = [distill.near_edges(part, operand, point, job["probe"]) for point in job["edges"]]
        record["edges_found"] = [len(edges) for edges in matches]
        edges = [edge for (edge,) in matches]
        record["import"] = distill.measure(part, operand, job["accuracy"])
        radius = job["radius"]
        feature = distill.fillet(part, edges, radius / distill.mm_per_unit(part), job["chain"],
                                 record, job.get("chain_angle"))
        (body,) = distill.solids(part)
        record["result"] = distill.measure(part, body, job["accuracy"])
        record["ball_residual"] = residuals(part, feature, radius, job["ball_residual"], supports)
        record["verdict"] = "builds"
        return record
    finally:
        distill.close_all()


if __name__ == "__main__":
    case, journal_sha = Path(sys.argv[1]), sys.argv[2]
    record = distill.guarded(run, distill.header(journal_sha), case, journal_sha)
    (case / "nx.json").write_text(json.dumps(record, indent=2))
    print(record["verdict"], record["why"], record.get("ball_residual"))
