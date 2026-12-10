import cadquery as cq
stock = cq.Workplane("YZ").cylinder(4, 5).val()
tool = cq.Workplane("XY").box(6, 12, 20).translate((0, -5, 0)).val()
base = stock.cut(tool)
trim = cq.Workplane("XY").box(2, 12, 12).translate((2, 0, 0)).val()
rebuilt = base.clean().cut(trim)
result = cq.Workplane(obj=rebuilt).edges("|X").chamfer(0.25)
