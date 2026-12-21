# Cylinder trim reproductions

## Reproducers on arris 0.14.0

```python
from arris import Loop, Segment
from arris.build import Sketch, Solid, Workplane

outline = Loop.path((2, 0), [Segment.arc((-2, 0), (0, 2)), Segment.arc((2, 0), (0, -2))])
angular = Sketch(Workplane.XY(), outline).extrude(3)
primitive = Solid.cylinder((0, 0, 0), (0, 0, 1), 2, 3)
lower = Solid.cylinder((0, 0, 0), (0, 0, 1), 2, 1)
upper = Solid.cylinder((0, 0, 1), (0, 0, 1), 2, 2)
axial = lower.fuse(upper)
```

All three bodies pass Full after fresh readback with zero unchecked rows.
The angular split's two native wall charts use binary64 π and −π at the
shared generator with X = −2 mm and Y = 0 mm. The native cylinder
surface uses raw `sin_cos`, which gives opposite nonzero Y at these
parameters. The primitive uses the same generator at zero and binary64 τ,
whose raw images also differ. The axial split retains two outward wall
patches in a single shell, sharing their z = 1 mm rim with opposing uses.
See the [angular](../../../../arris-gym/tests/fixtures/regression/arris-cylinder-angular-trim/)
and [axial](../../../../arris-gym/tests/fixtures/regression/arris-cylinder-axial-subdivision/)
regression fixtures and
[arris-gym ADR-0062](../../../../arris-gym/docs/adr/0062-defer-cylinder-grading-with-rounded-angular-trims.md).

## Earlier main replay

At `cf45d0c9`, the primitive, angular split and axial split retain the
three arrangements above. The [shared comparison](../../ideas/exact-world-space-trim-evidence.md#evidence)
treats the axial join as a coverage control. Even exact agreement at
the join alone would leave the rest of the wall to account for.

## Cardinal feasibility on 01621798

On 2026-12-21 the ten pinned Gym bodies supplied a unique interpretation
of all 82 coedge occurrences **under the following proposed encoding**.
This establishes feasibility for decision A. It cannot recover arbitrary
construction intent. The exact region would need authority by ADR.
In particular the raw evaluations at either end of a seam still disagree.
Neither Full nor the periodic shifts of ADR-0100 nor the rounding test
in ADR-0136 grants that authority.

### Occurrences from fresh native bytes

Each group is one face's sole loop in stored order, with the effective
sign on the exported edge index. Body and shell signs were positive.
For traversal also reverse the order on the negative face (first cap).
All walls face outward. Every index occurs twice with opposite signs.

| Pattern | Loops in shell order |
| --- | --- |
| P | −0 / +0 +1 −2 −1 / +2 |
| T | −0 / +1 / +0 +2 −1 −2 |
| H | −1 −0 / +2 +3 / +0 +5 −2 −4 / +1 +4 −3 −5 |
| A | −0 / +0 +1 −2 −1 / +4 −3 −4 +2 / +3 |

Default center (0,0), radius 2, local X and Z along +X and +Z,
world z from 0 to 3. A ray below is relative to the axis.

| Gym program | Pattern | Spatial distinction |
| --- | --- | --- |
| cylinder | P | seam +X |
| cylinder-reversed-axis | P | X = −X, Z = −Z, z from 3 to 0, clockwise forward rims viewed from +Z |
| cylinder-turned-seam | T | X = +Y, seam +Y |
| cylinder-shifted | P | center (1,−2) |
| cylinder-shorter | P | z from 0 to 2 |
| cylinder-next-radius | P | radius 2 + 2⁻⁵¹ |
| cylinder-extra-material | P twice | second shell indices +3, center (8,0), radius 1 |
| cylinder-split | H | generators 4 and 5 at +X and −X |
| arris-cylinder-angular-trim | H | same two half walls |
| arris-cylinder-axial-subdivision | A | rim 2 at z = 1, seam edges 1 and 4 |

### Enumeration and proof

Restrict this probe to the following alphabet. Reject a missing or
nonunique match, including any unsupported arithmetic. Treat finite
coordinates as exact dyadics, identifying signed zeros. Check right-handed
signed coordinate frames with vertical Z. All spatial sums in these rows
are exactly representable. A decoder can require zero residual on checked
sums and differences and reject overflow.

1. The cylinder axis fixes horizontal center and the stored positive radius
   fixes scale. Each circle has this center in XY, the same radius and
   the same Z direction. Its origin fixes height. Each plane here has
   exactly the rim origin. Project the entire ordered circle basis into
   the plane basis, retaining radius and zero center. This gives the cap
   pcurve including both signs of the axes. In H, circles 1 and 3 use
   (−X,−Y), all other circles use the corresponding wall basis.
2. Use the circle's X ray as start. Check the vertex exactly at center
   plus radius times this ray. The opposite endpoint candidate is its
   antipode or the same point, checked exactly against the end vertex.
   Enumerate forward spans in units of half turns, with 0 for empty,
   1 for antipodal, 2 for a full turn. No repeated winding is eligible.
   Require range [0,nP] for n units, with P the binary64 constant
   0x1.921fb54442d18p+1. A longer positive integral winding would require
   at least 3P. Negative traversal follows effective orientation.
   The ordered basis fixes the tangent, so exchanging complementary
   arcs cannot preserve both the basis and the direction.
3. In these wall charts the rim line has origin (jP,v), direction (1,0),
   where v is the exact signed height from the wall origin along its Z.
   Require j even for +local X and odd for −local X. The other end
   has index j+n. A generator has spatial origin at its first vertex,
   direction wall Z and range [0,h] with h the exact positive distance
   along Z to its last vertex. Require both vertices on the specified
   radial ray at the rim heights. Its chart line has origin (kP,0),
   direction (0,1), k the index at that side. Use integer indices for
   joins. For this probe indices −1,0,1,2 suffice, all encoded distinctly.
   A bounded extension to chart translates can check injectivity of its
   own table before admitting extra indices.
4. Match the four sides cyclically in chart order, including both copies
   of a seam. Require identical j and n on both rims, both generator
   columns j and j+n and positive height. Require opposite uses of the
   same world interval and a complete cap cycle with total two units.
   P and T have (j,n) = (0,2). A has (0,2) twice with local h = 1 and
   2 and exact world intervals [0,1] and [1,3]. H has (0,1) and (−1,1).
   Thus both empty and extra turns fail the widths or cap total.
   The distinct chart columns, spatial rays, ordered tangent, shared
   ranges and incidences jointly fix winding. No raw angle alone decides
   it. The two H charts meet at opposite representations of −X.
   The signed frame change permutes rays and changes the sign of world
   sweep when Z reverses. Full turns still cover the same disc and wall.

### Controls

- H edge 0 forward and edge 1 backward start at +X and end at −X on
  z = 0. The first midpoint ray is +Y and the second −Y by their ordered
  bases. Endpoint pairs alone would merge the complementary semicircles.
- Change only P's high seam column to the next float above 2P. No
  permitted index encodes it. At A's join change the upper wall's lower
  rim v to +2⁻⁵² (gap) or −2⁻⁵² (overlap). The chart then gives
  1 ± 2⁻⁵² instead of the spatial rim's 1 and misses the generator
  ends. All three alterations survived binary import and passed Full
  with zero unchecked rows. All three fail the exact tests above.
- At the two adjacent bore positions both spatial rims and the wall
  retained x = 0x1.0010624dd2f1bp+2 and 0x1.0010624dd2f1cp+2
  respectively. Keep these supports distinct. Cap projection is outside
  this probe.

### Replay

From the Arris checkout with GYM set to the Gym checkout, use Python
3.12 with the Arris release binding built from 01621798 (same crate
sources as 89b84e1e). Run in a clean temporary directory as below.
The trace prints both analytic representations and vertices per use
for comparison with the tables. The mutation indices refer to this pin.

```sh
D=$(mktemp -d)
git -C "$GYM" archive 2f0626a56a733decac4deaec9da37a16ab02f434 -- \
  'tests/fixtures/reconstruction/cylinder*/program.py' \
  'tests/fixtures/regression/arris-cylinder-*/program.py' > "$D/cylinders.tar"
(cd "$D" && echo 'de417f25adb6f7a0b49c6d25aadc57ecdb85cad9db8d0ab2a5aaf9478f5a48a7  cylinders.tar' | sha256sum --check --strict)
tar -xf "$D/cylinders.tar" -C "$D"
cd "$D"
python3 - <<'PY'
from pathlib import Path
import math, json, runpy, arris
from arris.build import Solid
def trace(name, s):
    m = arris.Model()
    b = m.read_body(s.model.write_body(s.body)).body
    for model, body in [(s.model,s.body),(m,b)]:
        r=model.check(body,"full")
        assert r.ok and not r.unchecked
    j=json.loads(m.write_body_json(b))
    Path(name+'.json').write_text(json.dumps(j, indent=2))
for path in sorted(Path('tests/fixtures').glob('*/*/program.py')):
    trace(path.parent.name,runpy.run_path(str(path))['result'])
for i,x in enumerate((4.001,math.nextafter(4.001,math.inf))):
    trace(f'bore{i}',Solid.box((-10,-10,-1),(10,10,1)).cut(Solid.cylinder((x,0,-2),(0,0,1),1,4)))
def load(name):
    return json.loads(Path(name+'.json').read_text())
for name,index,axis,value in [
    ('cylinder',2,0,math.nextafter(math.tau, math.inf)),
    ('arris-cylinder-axial-subdivision',9,1,2.0**-52),
    ('arris-cylinder-axial-subdivision',9,1,-2.0**-52)]:
    j=load(name)
    j['model']['curve2s'][index]['value']['Line']['origin'][axis]=value
    m=arris.Model()
    b=m.read_body_json(json.dumps(j)).body
    n=arris.Model()
    c=n.read_body(m.write_body(b)).body
    r=n.check(c,'full')
    assert r.ok and not r.unchecked
    q=json.loads(n.write_body_json(c))['model']['curve2s']
    assert q[index]['value']['Line']['origin'][axis]==value
    print(name,index,value.hex())
for i in range(2):
    d=load(f'bore{i}')['model']
    print([a['value'][k]['frame']['origin'][0].hex()
           for col,k in [('curves','Circle'),('surfaces','Cylinder')]
           for a in d[col] if k in a['value']])
for path in sorted(Path('tests/fixtures').glob('*/*/program.py')):
    d=load(path.parent.name)['model']
    def fetch(k,h):
        return d[k][h['index']]['value']
    for shell in d['shells']:
        for face in shell['value']['faces']:
            f=fetch('faces',face['id'])
            row=[]
            for c in f['loops'][0]['coedges']:
                e=fetch('edges',c['edge'])
                g=e['geometry']['Curve']
                curve=fetch('curves',g['curve'])
                p=fetch('curve2s',c['pcurve'])
                print(curve,g["range"],p,fetch("vertices",e["start"])["point"],
                      fetch("vertices",e["end"])["point"],fetch("surfaces",f["surface"]))
                row.append(('+' if face['orientation']==c['orientation'] else '-')+
                           str(c['edge']['index']))
            print(path.parent.name,*row)
PY
```

## Query acceptance

The cylinder query applies [ADR-0152](../../adr/0152-decode-cardinal-cylinder-trims.md)
to the pinned programs. Run from the Arris checkout with the archive above
extracted to `$D` and the candidate Arris wheel installed in a Python 3.12
environment.

```sh
ARRIS_ORACLE_CACHE=off cargo nextest run -p arris-ops --test cylinder_trim_images
GYM_FIXTURES="$D/tests/fixtures" python -m pytest -q crates/arris-py/tests/test_cylinder_trim_images.py
```

The seeded Rust integration property covers both bounded chart translations,
full and half walls, and all eight signed cardinal frames. A primitive queried
with an 11-step budget stops at its first pairing tick. Retrying yields the
same complete regions and preserves the native bytes.
