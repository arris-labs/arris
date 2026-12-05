# Overlapping chamfers on an annular face

The [Rust fixture](fixture.json) and its
[follow-on cut](../chamfer-two-rims-use-up-face-then-cut/fixture.json)
test the blend-too-large refusal on a ring with a 4-wide annulus. The
[Python tangency tests](../../../../crates/arris-py/tests/test_tangency.py)
also exercise the Gym reduction. They drill a radius-1.635 bore through
a radius-3.84 cylinder of height 8, then select both rims of its top
annulus. The distance 1.1025 makes the two contacts meet. At 1.51 they
overlap by 0.815. Both distances return `OpDegenerateError` with the
blend-too-large reason, the rim edges and their shared face, in both
selection orders. The native model bytes are identical across each
refusal. The 1.55 × 0.93 through-keyway centred at (0, 1.635) is never
called after the overlap.

## Analytic controls

With outer radius `R`, inner radius `r` and height `h`, the stock has
volume `π (R² − r²) h`, area `2π ((R + r) h + R² − r²)` and
centroid at height `h/2`. At chamfer distance `d = 1.0` the top
annulus retains a band of width `R − r − 2d = 0.205`. Pappus's
centroid theorem, applied to the two triangular meridian sections,
gives removed volume `ΔV = π d² (R + r)`, with centroid at height
`h − d/3`. Subtract its moment from the stock moment to get the new
centroid. The two bevels reduce the area by
`2π (R + r) d (2 − √2)`.

| Body | Volume | Area | Centroid |
|---|---:|---:|---|
| Drilled stock | 303.4118768910486 | 351.056485677228 | (0, 0, 4) |
| Chamfered at 1.0 | 286.2116571126445 | 330.90517473644564 | (0, 0, 3.779647435897436) |

Both bodies have one shell and genus one and pass Full with zero
violations and unchecked rows before and after native read-back.

## Pinned Gym reduction

The [frozen oracle report][oracle] at Gym
`fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` records CadQuery 2.3.0
and Open CASCADE 7.9.3.0 returning `invalid`
(`BRepCheck_Analyzer: shape is not valid`). Its full program SHA-256
is `bf8c15b5d89bcb29e32a312a8bdc48cbb8a361039012e64e8dec0949e4e04c93`.

The regression passes all five executions with `--runxfail` on the
release-mode Arris wheel from `4aae6a2319729837f8a6ffb7db47100a2d67ac61`
(SHA-256 `37727e1dd2c4710bed8c0150455308f329780783e0123b23d94227ea2ccffeca`).
The Gym sandbox stock ending at `.hole(3.27)` passes Full after native
read-back. The prefix ending at `.chamfer(1.51)` (SHA-256
`a142c1ea556d749a07b55e1e111046e96b2ab65dba444aead498c4e3eb4766af`)
and the full program each return the same `OpDegenerateError` for the
blend with handles `+e6`, `+e1` and `+f7` and no result body.

## BenchCAD cam and overlap cohort

The same release wheel and Gym runner replayed BenchCAD `code_gen` at
`5919f578ab09ec283603a082fab07c7639ab56eb`. In
`cam_000896_s20260505`, the stock through line 14, `.hole(3.27)`,
has 69 faces, one shell and genus one. It passes Full after native
read-back with zero violations and unchecked rows. The first operation
to refuse is `.chamfer(1.51)` at line 17. Both the prefix through that
operation and the complete cam return the same `OpDegenerateError`
with `BlendTooLarge` and handles `+e200`, `+e193`, and `+f75`.
Both return without a result body. The frozen oracle for the complete
cam reports `invalid` (`BRepCheck_Analyzer: shape is not valid`).

| Cam prefix | Program SHA-256 |
| --- | --- |
| Stock through `.hole(3.27)` | `7f3b748367c94bfaedb48e92520cfd784eef827b6e8b48e114e0b18bcd19ca18` |
| Through `.chamfer(1.51)` | `3ca1ba07b1f4a80f17ceb98b7e0436c0ac18a1133f9d3c17bc17af29770fc3cc` |

The [frozen BenchCAD inputs][cohort] at Gym
`1d577e97620336a122099bce4d01f66d7b4abe82` identify ten programs
whose verdict points to
`tests/fixtures/regression/cq-chamfers-overlap-on-a-face`. From the
locked runner, with the frozen oracle rows and verdicts and fresh
output and chunk directories, run

```sh
.venv/bin/python -E -s tools/cq_corpus.py --corpus benchcad \
  --slice "$slice" --replay-oracle-rows "$oracle" --verdicts "$verdicts" \
  --out-dir "$out" --work-dir "$chunks" --workers 4 --timeout 30
```

All ten source hashes and oracle rows matched the frozen data. All ten
oracle statuses were `invalid`. Every Arris row returned
`arris_refusal` with `OpDegenerateError`, the blend-too-large reason
and the exact rim and face handles in its frozen refusal. The
comparison uses the reason and handles because the current message
also describes another trim case.

| Program | Program SHA-256 | Refusal entities |
| --- | --- | --- |
| `bucket_002516_s20260505` | `286d5e4469545a42878dc4f76e84f9ddc16dd08928f54acd9f740934e495765d` | `+e3`, `+e4`, `+f2` |
| `bucket_009912_s20260505` | `c4db727592f319f295c14c986ccbf09a48657dd16b4ab80f45ca6ae249239d17` | `+e3`, `+e4`, `+f2` |
| `cam_000896_s20260505` | `0c2db522b3e03ce595f421d471b9dfa93e7422c2770fa440463589555168b44f` | `+e200`, `+e193`, `+f75` |
| `cam_004951_s20260505` | `adbe10b742a091b5ca10a05efd7d75c24016e0cd66bde09c588afc140adba45e` | `+e200`, `+e193`, `+f75` |
| `cam_007606_s20260505` | `5bf8307d21a15cb5af02109af48b78387a32911e0688754c65fe4145703fe8f1` | `+e198`, `+e193`, `+f74` |
| `cam_011690_s20260505` | `beb9b6ee97531b4ceb3126ad19e9bbdc0c1bb36b0eaee9a62ca8cd031318ac31` | `+e200`, `+e193`, `+f75` |
| `pipe_flange_016767_s20260505` | `4c54a0d570b195c7e400905a9567d750042da003f65d954f2d6649f235d3182a` | `+e74`, `+e67`, `+f50` |
| `shaft_collar_016155_s20260505` | `458ba061b5e3f1c47be5cf92cd594b15741320e7a2e3141e1fa01e1c248b8e77` | `+e11`, `+e4`, `+f12` |
| `shaft_collar_017314_s20260505` | `23fae5aa2be83cad85ef025748ff3539d07cf6926e18e7d7701e28a6fe13ea55` | `+e13`, `+e4`, `+f12` |
| `worm_screw_001803_s20260505` | `f42020f72cb32fe178dd5dcd2fc691f436972f08230086fb53db3fd94aa4963b` | `+e8`, `+e0`, `+f6` |

| Replay input or report | SHA-256 |
| --- | --- |
| Gym `tools/cq_corpus.py` | `c3b13652b8b5c470bef796e701ed9e7deda86c3c3880a45b139e3c6e7d403b66` |
| Gym `uv.lock` | `047686fb89be871d5472f331d8c03e2ca81d0781e55a484def5c10a4e815318b` |
| Frozen `fidelity.json.gz` | `1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620` |
| Frozen `oracle.jsonl.gz` | `dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d` |
| Frozen `verdicts.json` | `2c958ad59d0fef7a91c428387805fbc43f9af86e6ac9af1e0beb9737dbf2cf6f` |
| Ten-stem slice | `0a39bf06bfdb47d7d879399bad01fc26677d3bb73e27e9c908fa0d44da63de69` |
| Gym reduction oracle report | `8e9583b747b1bf8980470bc427d3cafed69bf289bd762ed840041c920c70b06d` |
| Cam oracle row, compact sorted JSON with trailing newline | `a2be30387132d38d85aeb478d5edbef529ad7dadf9f20dee9b348ee6c4288566` |
| Runner's fidelity table digest | `4d1b7d9f852823d472d472ca7ef4d7450d7d795a10af04158d83a4374d287222` |
| Runner's oracle rows digest | `d6c83f21aed6bde294b9ce34bc6a011c8687d34b58bbd773c94fc4791c1cd895` |
| Emitted `arris-report.json` | `b050b1b047ea60664aa86d69a80fb02822678d60246fd3adb5342fff93e25493` |

[cohort]: https://github.com/arris-labs/arris-gym/tree/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/benchcad
[oracle]: https://github.com/arris-labs/arris-gym/blob/fe5a8446823e3e9d144b012dd5b1fc7a4d59708e/tests/fixtures/regression/cq-through-keyway-after-overlapping-chamfers/oracle.json
