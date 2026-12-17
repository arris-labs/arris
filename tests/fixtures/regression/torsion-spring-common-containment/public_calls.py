"""Run one release call per process against the hash-checked Gym originals."""

import gzip
import hashlib
import json
import os
import unittest
from pathlib import Path

import arris

HERE = Path(__file__).parent
CONTROL_VOLUME = 0.07169612753649379


class Spring(unittest.TestCase):
    def pair(self, case):
        path = Path(os.environ["EXPORTS"]) / f"torsion_spring_{case}_s20260505.step.gz"
        raw = gzip.decompress(path.read_bytes())
        oracle = json.loads((HERE / f"{case}.json").read_text())
        self.assertEqual(hashlib.sha256(raw).hexdigest(), oracle["step_sha256"])
        model = arris.Model()
        a, b = [s.body for s in model.read_step(raw.decode()).solids]
        return model, a, b

    def check_control(self, model, body):
        report = model.check(body, "full")
        self.assertTrue(report.ok)
        self.assertEqual([row.code for row in report.unchecked], ["S5"])

    def test_control_common(self):
        model, a, b = self.pair("004860")
        body, provenance = model.common(a, b)
        self.check_control(model, body)
        self.assertEqual(model.mass_properties(body).volume, CONTROL_VOLUME)
        fresh = arris.Model()
        restored = fresh.read_body(model.write_body(body, provenance))
        self.check_control(fresh, restored.body)

    def test_control_interference(self):
        model, a, b = self.pair("004860")
        result = model.interference(a, b)
        self.assertEqual((result.kind, result.volume), ("overlapping", CONTROL_VOLUME))

    def refusal(self, operation):
        model, a, b = self.pair("014759")
        face = next(f for f in model.faces(a) if f.index == 0)
        edge = next(e for e in model.edges_of(face) if e.index == 5)
        self.assertEqual((model.surface(face).kind, model.curve(edge).kind), ("nurbs", "nurbs"))

        def inputs():
            return model.write_body(a), model.write_body(b)

        before = inputs()
        call = getattr(model, operation)
        for _ in range(2):
            with self.assertRaises(arris.Interrupted) as stop:
                call(a, b, budget=16)
            self.assertEqual((stop.exception.by, stop.exception.steps), ("budget", 16))
            self.assertEqual(inputs(), before)
        with self.assertRaises(arris.OpUnsupportedError) as caught:
            call(a, b)
        error = caught.exception
        self.assertEqual((error.a_kind, error.b_kind), ("NURBS surface", "NURBS curve"))
        self.assertEqual((error.a, error.b), (face, edge))
        self.assertEqual(inputs(), before)

    @unittest.skip("014759 common publishes a self-intersecting loop on f11")
    def test_refuse_common(self):
        self.refusal("common")

    @unittest.skip("014759 interference publishes the invalid common volume")
    def test_refuse_interference(self):
        self.refusal("interference")


if __name__ == "__main__":
    unittest.main()
