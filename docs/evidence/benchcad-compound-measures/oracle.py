"""Measure the original BenchCAD STEP solids with the pinned Arris oracle."""

from hashlib import sha256
import gzip
import json
from math import fsum, sqrt
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
from OCP.gp import gp_Pnt

# This evidence script has the same oracle environment as tools/oracle/expected.py.
RECORD = Path(__file__).resolve().parent
sys.path.insert(0, str(RECORD.parents[2] / "tools/oracle"))

from oracle import occt_version, step
from oracle.measure import DEFAULT_TOLERANCES, measure, own_measures, solids

IDS = ("flat_link_009653", "knob_008648", "torus_link_017596", "hollow_tube_013566")


def properties(volume, area, centroid, inertia):
    return {
        "volume": volume,
        "area": area,
        "centroid": centroid,
        "first": [volume * c for c in centroid],
        "inertia": inertia,
    }


def sum_properties(parts):
    volume = fsum(part["volume"] for part in parts)
    first = [fsum(part["first"][i] for part in parts) for i in range(3)]
    centroid = [q / volume for q in first]
    inertia = [[0.0] * 3 for _ in range(3)]
    shifts = [[c - x for c, x in zip(part["centroid"], centroid, strict=True)] for part in parts]
    for i in range(3):
        for j in range(3):
            inertia[i][j] = fsum(
                part["inertia"][i][j]
                + part["volume"] * ((fsum(x * x for x in d) if i == j else 0.0) - d[i] * d[j])
                for part, d in zip(parts, shifts, strict=True)
            )
    return {
        "volume": volume,
        "area": fsum(part["area"] for part in parts),
        "centroid": centroid,
        "first": first,
        "inertia": inertia,
    }


def measured(shape):
    result = measure(shape, [], DEFAULT_TOLERANCES["probe"], read=True)
    physical = properties(*(result[k] for k in ("volume", "area", "centroid", "inertia")))
    return {**physical, "counts": result["counts"], **own_measures(shape, result)}


def diagonal(x, y, z):
    return [[x, 0.0, 0.0], [0.0, y, 0.0], [0.0, 0.0, z]]


def plate(z):
    length, y, h, cut = 135.26, 31.21 / 2, 13.525 / 2, 0.52
    cross_section = 4 * y * h - 2 * cut**2
    volume = length * cross_section
    perimeter = 4 * (y + h) - 8 * cut + 4 * sqrt(2) * cut
    # From the rectangular cross section, remove four copies of the
    # integral of (d - u)² over 0 <= u <= cut and 0 <= v <= cut - u.
    def corners(d):
        return 4 * (d**2 * cut**2 / 2 - d * cut**3 / 3 + cut**4 / 12)

    xx = volume * length**2 / 12
    yy = length * (4 * h * y**3 / 3 - corners(y))
    zz = length * (4 * y * h**3 / 3 - corners(h))
    return properties(volume, 2 * cross_section + perimeter * length, [0.0, 0.0, z],
                      diagonal(yy + zz, xx + zz, xx + yy))


def case(parts, analytic=None):
    combined = sum_properties(parts)
    record = {"solids": parts, "combined": combined}
    if analytic is not None:
        record["analytic"] = {"solids": analytic, "combined": sum_properties(analytic)}
    return record


def capture(directory):
    hashes = {
        file: digest for digest, file in
        (line.split() for line in (RECORD / "SHA256SUMS").read_text().splitlines())
    }
    result = {"occt": occt_version(), "cases": {}}
    with TemporaryDirectory() as work:
        step_file = Path(work) / "original.step"
        for stem in IDS:
            archive = f"{stem}_s20260505.step.gz"
            compressed = (directory / archive).read_bytes()
            if sha256(compressed).hexdigest() != hashes[archive]:
                raise ValueError(f"{archive}: original archive hash changed")
            raw = gzip.decompress(compressed)
            step_file.write_bytes(raw)
            parts = [measured(solid) for solid in solids(step.read(step_file))]
            if not parts:
                raise ValueError(f"{archive}: OCCT transferred no solids")
            case_record = case(parts)
            case_record["archive_sha256"] = hashes[archive]
            case_record["step_sha256"] = sha256(raw).hexdigest()
            result["cases"][stem] = case_record
        plates = result["cases"]["hollow_tube_013566"]
        analytic = [plate(-19.2475), plate(19.2475)]
        plates["analytic"] = {"solids": analytic, "combined": sum_properties(analytic)}
        if raw.count(b"-67.6300002") != 8:
            raise ValueError("the hollow-tube control requires exactly eight substitutions")
        step_file.write_bytes(raw.replace(b"-67.6300002", b"-67.63"))
        result["cases"]["snapped"] = case(
            [measured(solid) for solid in solids(step.read(step_file))], analytic
        )
        box = BRepPrimAPI_MakeBox(gp_Pnt(200, 200, 200), 1.0, 1.0, 1.0).Solid()
        result["cases"]["plate_and_box"] = case(
            [plates["solids"][0], measured(box)],
            [analytic[0], properties(1.0, 6.0, [200.5] * 3, diagonal(*([1 / 6] * 3)))],
        )
    return result


if __name__ == "__main__":
    print(json.dumps(capture(Path(sys.argv[1])), indent=2, allow_nan=False))
