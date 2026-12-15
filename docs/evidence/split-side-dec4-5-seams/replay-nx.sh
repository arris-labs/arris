#!/usr/bin/env bash
# Run the pinned native jobs and measure rolling-ball residuals before export.
set -euo pipefail

evidence="$(cd "$(dirname "$0")" && pwd)"
nx_checkout="$(cd "${1:?pass the nx-distill checkout}" && pwd)"
capture="${2:?pass a new output directory}"
shift 2
test "$#" -gt 0
sha="$(git -C "$nx_checkout" rev-parse --short HEAD)"
if [[ "$sha" != 62c6209 ]] || ! git -C "$nx_checkout" diff --quiet HEAD -- journal tools/nx_run.sh; then
    echo "NX replay requires nx-distill at 62c6209 with its pinned journal and launcher" >&2
    exit 1
fi
nx_host="$(sed -n 's/.*ssh alias: `\([^`]*\)`.*/\1/p' "$nx_checkout/docs/notes/machine.md")"
: "${nx_host:?NX SSH alias is missing from docs/notes/machine.md}"
journal="$evidence/nx_contacts.py"
journal_sha="$sha+$(sha256sum "$journal" | cut -c 1-12)"
remote='C:/nx-distill'
scp -q "$nx_checkout/journal/distill.py" "$nx_host:$remote/"
scp -q "$journal" "$nx_host:$remote/arris_dec4_5_contacts.py"

mkdir -- "$capture"
capture="$(cd "$capture" && pwd)"
for fixture in "$@"; do
    slug="${fixture##*/}-contacts"
    source="$fixture/nx/contacts"
    target="$capture/$slug"
    mkdir "$target"
    cp "$source/job.json" "$target/"
    gzip -dc "$source/operand.step.gz" > "$target/operand.step"
    ssh "$nx_host" "if not exist C:\\nx-distill\\cases\\$slug mkdir C:\\nx-distill\\cases\\$slug"
    scp -q "$target/job.json" "$target/operand.step" "$nx_host:$remote/cases/$slug/"
    {
        printf '$Case = '\''C:\\nx-distill\\cases\\%s'\''; $Sha = '\''%s'\''\n' "$slug" "$journal_sha"
        sed 's/\\distill\.py/\\arris_dec4_5_contacts.py/' "$nx_checkout/journal/run_case.ps1"
    } | ssh "$nx_host" powershell -NoProfile -Command -
    files="$(ssh "$nx_host" "cd /d C:\\nx-distill\\cases\\$slug && dir /b nx.json result.step journal.log 2>nul" | tr -d '\r')"
    for file in $files; do
        scp -q "$nx_host:$remote/cases/$slug/$file" "$target/"
    done
done
