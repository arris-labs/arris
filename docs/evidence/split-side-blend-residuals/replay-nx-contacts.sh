#!/usr/bin/env bash
# Sample a blend on the native operand saved by the NX launcher.
set -euo pipefail

evidence="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$evidence/../../.." && pwd)"
nx_checkout="$(cd "${1:?pass the nx-distill checkout}" && pwd)"
case_dir="$(cd "${2:?pass a completed native NX case directory}" && pwd)"
fixture="$(cd "${3:?pass its Arris fixture directory}" && pwd)"
output="${4:?pass a new output directory}"
wall_step="${5:-}"
: "${NX_HOST:?set the NX SSH alias from nx-distill/docs/notes/machine.md}"

if [[ "$(git -C "$nx_checkout" rev-parse --short HEAD)" != 62c6209 ]] ||
    ! git -C "$nx_checkout" diff --quiet HEAD -- journal tools/nx_run.sh; then
    echo "NX contact replay requires nx-distill at 62c6209 with its pinned journal and launcher" >&2
    exit 1
fi

mkdir -- "$output"
output="$(cd "$output" && pwd)"
python3 - "$case_dir" "$fixture" "$output" "$wall_step" <<'PY'
import json
import sys
from pathlib import Path

case_dir, fixture, output = map(Path, sys.argv[1:4])
report = json.loads((case_dir / "nx.json").read_text())
assert report["verdict"] in ("builds", "export-failed"), report["why"]
recipe = json.loads((fixture / "fixture.json").read_text())
steps = {step["name"]: step for step in recipe["steps"]}
split = steps["side"]
wall = steps[sys.argv[4] or ("bore1" if split["side"] > 0 else "target")]
job = json.loads((case_dir / "job.json").read_text())
job["ball_residual"] = 16
job["split_rim_supports"] = {
    "split_plane_normal": split["plane"]["normal"],
    "wall_radius": wall["radius"],
}
(output / "job.json").write_text(json.dumps(job, indent=2) + "\n")
PY

original="$repo/tests/fixtures/blend/split-side-fillet-full/nx_diagnostics.py"
diagnostic="$evidence/nx_contact_diagnostics.py"
sha="62c6209+$(sha256sum "$diagnostic" | cut -c 1-12)"
remote='C:/nx-distill'
case_slug="${case_dir##*/}"
slug="$case_slug-residuals"
scp -q "$original" "$NX_HOST:$remote/arris_split_rim_diagnostics.py"
scp -q "$diagnostic" "$NX_HOST:$remote/"
ssh "$NX_HOST" "if not exist C:\\nx-distill\\cases\\$slug mkdir C:\\nx-distill\\cases\\$slug"
ssh "$NX_HOST" "copy /y C:\\nx-distill\\cases\\$case_slug\\imported.prt C:\\nx-distill\\cases\\$slug\\imported.prt"
scp -q "$output/job.json" "$NX_HOST:$remote/cases/$slug/"
{
    printf '$Case = '\''C:\\nx-distill\\cases\\%s'\''; $Sha = '\''%s'\''\n' "$slug" "$sha"
    sed 's/\\distill\.py/\\nx_contact_diagnostics.py/' "$nx_checkout/journal/run_case.ps1"
} | ssh "$NX_HOST" powershell -NoProfile -Command -
scp -q "$NX_HOST:$remote/cases/$slug/nx.json" "$NX_HOST:$remote/cases/$slug/journal.log" "$output/"
python3 - "$output/nx.json" <<'PY'
import json
import sys
from pathlib import Path

report = json.loads(Path(sys.argv[1]).read_text())
assert report["verdict"] == "builds", report["why"]
assert report["ball_residual"]["faces"]
PY
