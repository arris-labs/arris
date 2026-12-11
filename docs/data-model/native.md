# Native representation

[Data model](../DATA-MODEL.md#native-format)

## Whole model

`arris-io::native` is `serde` of the `Model` under a version header
(`NATIVE_VERSION`): the `Precision`, then every arena's slots in index
order — each slot its generation and, when live, its entity with its ids
as integer pairs — freed slots included, so the model read back has the
same ids and mints the same next one; the adjacency indices are derived
and rebuilt on the way in. Decoding validates the representations of
frames, NURBS, intervals and precision. The checker still owns geometric
and topological invariants. A dangling reference is stored as written
and is the checker's M1 to report. Deterministic byte-for-byte for the
same model (`BTreeMap`s and the shortest round-trip decimal in JSON). A
model that round-trips through it dumps identically before and after,
with the same ids (`arris-io`'s native tests). Use `to_bytes`/`from_bytes`
over `postcard` for storage or `to_json`/`from_json` for diffs. The schema
is the model; for the whole model a file of another
version is `NativeError::Version`, a refusal, since a version bump there
is a design delta that comes with a migration or with exactly this
refusal. Body bytes take the other road: every earlier version reads.

## Body bytes

**Body bytes** (`arris_io::body`, ADR-0029) are the format a body
outlives the release that wrote it in. `body::write` imports one body
into a fresh model under the writer's `Precision` — so its geometry and
topology are dense from zero whatever holes the writer's model had — and
encodes that model with the record as the writer holds it and the map
from the writer's ids to the dense ones, under a `BODY_MAGIC` of eight
bytes and `BODY_VERSION`; `body::to_json` is the same body as one line of
JSON, for diffs. Both are deterministic byte for byte. `body::read`
decodes, migrates an earlier version to `BODY_VERSION` one version at a
time through `body::compat`, refuses a newer one (`BodyError::Version`),
refuses a tolerance below the target's `min_tolerance` (one above its
`max_tolerance` reads, ADR-0060) rather than rescaling it (`BodyError::Precision`, naming the entity in
the writer's ids), imports into the caller's model inside a transaction
and runs the checker at `Level::Full` in every build profile. It returns
the body, the record and the map from the writer's ids to the caller's,
or a typed `BodyError` with the caller's model left as it was. A
version's bytes are frozen: one blessed `.bin`, `.json` and dump per
guard body under `crates/arris-io/tests/body/v<N>/` — together covering
every curve, surface and pcurve kind, a consumer-keyed record and a
boolean's record with foreign origins — is read in the suite forever, so
a change to a type that alters how an old file decodes fails a test
instead of shipping. An entity of the record outside the body (a
boolean's operands) is foreign and stays in the writer's ids
([foreign origins](provenance.md#mapping-records-and-foreign-origins)).

## Text dump

The text dump (`arris_debug::dump_text(&model, body)`) is a different
thing: a human-readable, deterministic listing that fixtures store as
`dump.txt` and tests diff. It has no reader and is never a format. Its
lines are: the model's `Precision`; the body with its kind; its shells,
faces, loops and coedges depth-first in iteration order ([adjacency and iteration](topology.md#adjacency-and-iteration)), each handle with its effective orientation (`+f0`, `-e1` —
a seam edge appears twice in its loop, once with each sign), each face
with its surface written out and each coedge with its pcurve; the free
edges and vertices; then `edges` (each once, with its vertices, curve,
range, tolerance and the curve written out) and `vertices` (point,
tolerance) in iteration order; then the Euler line `euler V/E/F/L/S
g<G> = <r>` where `G` is the genus the counts imply and `r` the residual
of the [Euler–Poincaré identity](../DATA-MODEL.md#invariants) once `G` is rounded down, `0` for a line
that closes. Every number is rounded to `DUMP_DECIMALS` (12) places with
trailing zeros trimmed, so an ulp never shows and a real change does; a
reference that does not resolve is written as its id and `?`, never
skipped, so the dump of an invalid body says where.
