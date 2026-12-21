# Planar bore trim images

The six occurrence tables freeze the signed coedge walk, exact spatial
curves and ranges, endpoints, supports and local pcurves seen in the
[pinned plan-entry replay](../../../../docs/evidence/backlog/planar-bore-trim-images.md#pinned-plan-entry-replay).
On each cap, the circular holes precede the rectangular outer loop.
Each side and wall has one outer loop. Edge ranks follow
first occurrence and link the two uses without reference to arena IDs.
Each row agrees between the live and native-read-back witnesses.

Pass an export directory as the second positional argument to
`docs/evidence/planar-bore-trim-images/replay.py` with the baseline
wheel installed, then run `occurrences.py` with that directory.
`measures.py` independently evaluates the corresponding
boolean constructions with OCCT. Its split case uses one wall per bore
and the Rust test accounts for the deliberate partition of one wall.
