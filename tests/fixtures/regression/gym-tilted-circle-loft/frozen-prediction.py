import cadquery as cq

# A gently curved hollow tube with enlarged ends and a reduced middle section.
control = [(-0.43, -0.07, 0), (-0.18, -0.13, 0), (0.18, 0.13, 0), (0.43, 0.07, 0)]

def section_wire(t, radius):
    u = 1.0 - t
    p = [u**3 * control[0][i] + 3*u**2*t * control[1][i] +
         3*u*t**2 * control[2][i] + t**3 * control[3][i] for i in range(3)]
    d = [3*u**2 * (control[1][i] - control[0][i]) +
         6*u*t * (control[2][i] - control[1][i]) +
         3*t**2 * (control[3][i] - control[2][i]) for i in range(3)]
    plane = cq.Plane(origin=p, normal=d)
    return cq.Workplane(plane).circle(radius).val()

stations = [
    (0.00, 0.105, 0.085),
    (0.04, 0.105, 0.085),
    (0.22, 0.075, 0.060),
    (0.39, 0.068, 0.053),
    (0.61, 0.068, 0.053),
    (0.78, 0.075, 0.060),
    (0.96, 0.105, 0.085),
    (1.00, 0.105, 0.085),
]

outer = cq.Solid.makeLoft([section_wire(t, ro) for t, ro, ri in stations])
inner = cq.Solid.makeLoft([section_wire(t, ri) for t, ro, ri in stations])
result = outer.cut(inner)