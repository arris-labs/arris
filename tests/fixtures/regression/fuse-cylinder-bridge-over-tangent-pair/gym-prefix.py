import cadquery as cq

lobe_radius = 0.25
body_height = 0.74
boss_radius = 0.16
boss_height = 0.22
bore_radius = 0.075

lobes = [
    cq.Solid.makeCylinder(lobe_radius, body_height, cq.Vector(x, y, 0))
    for x, y in ((0.25, 0), (-0.25, 0), (0, 0.25), (0, -0.25))
]
body = lobes[0]
for lobe in lobes[1:3]:
    body = body.fuse(lobe)

result = body
