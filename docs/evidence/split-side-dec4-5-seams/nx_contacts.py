"""Measure each of these NX fillet faces against the recipe's contour supports."""

import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import distill

SCALE = 100


def ball_residual(part, feature, radius, grid, accuracy):
    unit_scale = distill.mm_per_unit(part)
    radius /= unit_scale
    scale = SCALE / unit_scale
    pairs = job["contour_supports"]
    supports = [
        [
            {
                **support,
                "point": [x * scale for x in support["point"]],
                **({"radius": support["radius"] * scale} if "radius" in support else {}),
            }
            for support in pair
        ]
        for pair in pairs
    ]
    faces = []
    for face in feature.GetFaces():
        u_min, u_max, v_min, v_max = distill.uf.Modeling.AskFaceUvMinmax(face.Tag)
        centres = []
        for i in range(grid):
            u = u_min + (u_max - u_min) * (i + 0.5) / grid
            for j in range(grid):
                v = v_min + (v_max - v_min) * (j + 0.5) / grid
                point, _, _, _, _, normal, _ = distill.uf.Modeling.AskFaceProps(face.Tag, [u, v])
                if distill.uf.Modeling.AskPointContainment(point, face.Tag) == 2:
                    continue
                centres.append([
                    [p + sign * radius * n for p, n in zip(point, normal)] for sign in (-1, 1)
                ])
        if not centres:
            raise ValueError(f"no trimmed samples for fillet face {face.Tag}")
        candidates = []
        for i, pair in enumerate(supports):
            for side in range(2):
                residuals = tuple(
                    max(abs(distill.distance(support, two_centres[side]) - radius)
                        for two_centres in centres)
                    for support in pair
                )
                candidates.append((max(residuals), i, residuals))
        _, selected, residuals = min(candidates)
        faces.append({
            "samples": len(centres),
            "support_pair": selected,
            "max_residuals": [gap * unit_scale for gap in residuals],
            "candidate_max_residuals": [gap * unit_scale for gap, _, _ in candidates],
        })
    if not faces:
        raise ValueError("NX blend feature has no faces")
    return {"grid": grid, "faces": faces}


if __name__ == "__main__":
    case, sha = Path(sys.argv[1]), sys.argv[2]
    job = json.loads((case / "job.json").read_text())
    distill.ball_residual = ball_residual
    reports = distill.main(str(case), sha)
    for name, report in reports.items():
        (case / name).write_text(json.dumps(report, indent=2))
        print(report["verdict"], report["why"], report.get("ball_residual"))
