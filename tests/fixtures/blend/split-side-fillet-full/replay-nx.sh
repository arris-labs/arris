#!/usr/bin/env bash
# Replay the fixture's archived NX inputs into a new output directory.
set -euo pipefail

fixture="$(cd "$(dirname "$0")" && pwd)"
archive="$fixture/nx-capture"
nx_checkout="$(cd "${1:?pass the nx-distill checkout}" && pwd)"
capture="${2:?pass a new output directory}"
diagnostic="$fixture/nx_diagnostics.py"

sha="$(git -C "$nx_checkout" rev-parse --short HEAD)"
if [[ "$sha" != 62c6209 ]] || ! git -C "$nx_checkout" diff --quiet HEAD -- journal tools/nx_run.sh; then
    echo "NX replay requires nx-distill at 62c6209 with its pinned journal and launcher" >&2
    exit 1
fi
nx_host="$(sed -n 's/.*ssh alias: `\([^`]*\)`.*/\1/p' "$nx_checkout/docs/notes/machine.md")"
: "${nx_host:?NX SSH alias is missing from docs/notes/machine.md}"

mkdir -- "$capture"
capture="$(cd "$capture" && pwd)"
for source in "$archive"/nx/arris-split-side-fillet-*-x100; do
    case_dir="$capture/nx/${source##*/}"
    mkdir -p "$case_dir"
    cp "$source/job.json" "$source/operand.step" "$case_dir/"
done
(
    cd "$capture"
    sha256sum --check "$archive/nx-inputs.sha256"
)
NX_HOST="$nx_host" "$nx_checkout/tools/nx_run.sh" "$capture"/nx/arris-split-side-fillet-*-x100

python3 - "$capture" "$fixture" <<'PY'
import json
import sys
from pathlib import Path

capture, fixture = map(Path, sys.argv[1:])
cases = (
    ("dec10-control", fixture),
    ("dec07-seam", fixture.with_name("split-cap-fillet-seam")),
)
for label, recipe_dir in cases:
    slug = f"arris-split-side-fillet-{label}-x100"
    base = capture / "nx" / slug
    report = json.loads((base / "nx.json").read_text())
    if report["verdict"] not in ("builds", "export-failed"):
        raise ValueError(f"NX verdict for {slug}: {report['verdict']}")
    recipe = json.loads((recipe_dir / "fixture.json").read_text())
    steps = {step["name"]: step for step in recipe["steps"]}
    job = json.loads((base / "job.json").read_text())
    job["ball_residual"] = 16
    job["split_rim_supports"] = {
        "split_plane_normal": steps["side"]["plane"]["normal"],
        "wall_radius": steps["cylinder"]["radius"],
    }
    target = capture / "nx-residuals" / f"{slug}-residuals"
    target.mkdir(parents=True)
    (target / "job.json").write_text(json.dumps(job, indent=2) + "\n")
PY

remote='C:/nx-distill'
sha+="+$(sha256sum "$diagnostic" | cut -c 1-12)"
scp -q "$diagnostic" "$nx_host:$remote/arris_split_rim_diagnostics.py"
for case_dir in "$capture"/nx-residuals/arris-split-side-fillet-*-residuals; do
    slug="${case_dir##*/}"
    base="${slug%-residuals}"
    ssh "$nx_host" "if not exist C:\\nx-distill\\cases\\$slug mkdir C:\\nx-distill\\cases\\$slug"
    ssh "$nx_host" "copy /y C:\\nx-distill\\cases\\$base\\imported.prt C:\\nx-distill\\cases\\$slug\\imported.prt"
    scp -q "$case_dir/job.json" "$nx_host:$remote/cases/$slug/"
    {
        printf '$Case = '\''C:\\nx-distill\\cases\\%s'\''; $Sha = '\''%s'\''\n' "$slug" "$sha"
        sed 's/\\distill\.py/\\arris_split_rim_diagnostics.py/' "$nx_checkout/journal/run_case.ps1"
    } | ssh "$nx_host" powershell -NoProfile -Command -
    scp -q "$nx_host:$remote/cases/$slug/nx.json" "$nx_host:$remote/cases/$slug/journal.log" "$case_dir/"
done

python3 "$fixture/nx_record.py" "$capture" > "$capture/nx-diagnostics.regenerated.json"
