"""Replay a pinned STEP pair in a fresh release model."""

import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path

import arris

HERE = Path(__file__).resolve().parent


def replay(case, operation, baseline):
    data = json.loads((HERE / f"{case}.json").read_text())
    path = Path(os.environ["EXPORTS"]) / f"torsion_spring_{case}_s20260505.step.gz"
    archived = path.read_bytes()
    assert hashlib.sha256(archived).hexdigest() == data["archive_sha256"]
    raw = gzip.decompress(archived)
    assert hashlib.sha256(raw).hexdigest() == data["step_sha256"]
    model = arris.Model()
    a, b = [solid.body for solid in model.read_step(raw.decode()).solids]
    call = getattr(model, operation)
    if baseline:
        try:
            call(a, b)
        except arris.OpInternalError as error:
            assert str(error) == data["baseline"][operation]
            return
        raise AssertionError("expected baseline cycle error")

    face, = (f for f in model.faces(a) if f.index == data["face_index"])
    edge, = (e for e in model.edges_of(face) if e.index == data["edge_index"])
    assert (model.surface(face).kind, model.curve(edge).kind) == ("nurbs", "nurbs")

    def inputs():
        return model.write_body(a), model.write_body(b)

    before = inputs() if case == "001140" else None
    if before is not None:
        for _ in range(2):
            try:
                call(a, b, budget=16)
            except arris.Interrupted as stop:
                assert (stop.by, stop.steps) == ("budget", 16)
                assert inputs() == before
            else:
                raise AssertionError("expected budget interruption")
    try:
        call(a, b)
    except arris.OpUnsupportedError as error:
        assert (error.a_kind, error.b_kind) == ("NURBS surface", "NURBS curve")
        assert (error.a, error.b) == (face, edge)
        if before is not None:
            assert inputs() == before
    else:
        raise AssertionError("expected named crossing refusal")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("case")
    parser.add_argument("operation", choices=("interference", "common"))
    parser.add_argument("--baseline", action="store_true")
    args = parser.parse_args()
    if not args.baseline:
        parser.exit(77, "Desired refusal pending the routing fix.\n")
    replay(args.case, args.operation, args.baseline)
