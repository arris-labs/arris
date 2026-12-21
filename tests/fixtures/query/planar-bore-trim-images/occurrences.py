"""Freeze native support and occurrence tables from the verified step 1 exports."""

import json
from pathlib import Path
import sys


def table(doc):
    arena = doc["model"]

    def get(kind, ref):
        return arena[kind][ref["index"]]["value"]

    ranks = {}
    edges = []
    shells = []
    for shell in get("bodies", doc["body"]["id"])["shells"]:
        faces = []
        for face in get("shells", shell["id"])["faces"]:
            data = get("faces", face["id"])
            loops = []
            for loop in data["loops"]:
                uses = []
                for coedge in loop["coedges"]:
                    ref = coedge["edge"]
                    rank = ranks.get(ref["index"])
                    if rank is None:
                        rank = len(edges)
                        ranks[ref["index"]] = rank
                        edge = get("edges", ref)
                        geom = edge["geometry"]["Curve"]
                        edges.append([
                            get("curves", geom["curve"]),
                            geom["range"],
                            get("vertices", edge["start"])["point"],
                            get("vertices", edge["end"])["point"],
                        ])
                    uses.append([rank, coedge["orientation"], get("curve2s", coedge["pcurve"])])
                loops.append(uses)
            faces.append([face["orientation"], get("surfaces", data["surface"]), loops])
        shells.append([shell["orientation"], faces])
    return [doc["body"]["orientation"], edges, shells]


if __name__ == "__main__":
    root = Path(sys.argv[1])
    tables = {}
    for path in sorted(root.glob("*-live.json")):
        name = path.name.removesuffix("-live.json")
        tables[name] = table(json.loads(path.read_text()))
        assert tables[name] == table(json.loads((root / f"{name}-import.json").read_text()))
    # Keep one case per line for diffing without repeating indentation.
    rows = [f"  {json.dumps(name)}: {json.dumps(row, separators=(',', ':'))}" for name, row in tables.items()]
    Path(__file__).with_suffix(".json").write_text("{\n" + ",\n".join(rows) + "\n}\n")
