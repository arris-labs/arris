import cadquery as cq
stock = cq.Workplane("YZ").cylinder(4, 5).val()
tool = cq.Workplane("XY").box(6, 12, 20).translate((0, -5, 0)).val()
base = stock.cut(tool)
result = cq.Workplane(obj=base.clean()).edges(">X").chamfer(0.25)
