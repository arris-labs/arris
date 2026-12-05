# Idea. Through bore in a filleted I-beam

- Status: Open
- Raised by arris-gym on arris 0.12.0
- BenchCAD `code_gen` at `5919f578ab09ec283603a082fab07c7639ab56eb` (CC-BY-4.0)

A through bore across the flange and web of a filleted I-beam should
leave one connected solid. On arris 0.12.0 the cut refuses with
`OpInternalError`. Both full programs, `i_beam_008928_s20260505` and
`i_beam_010860_s20260505`, report this error:

```text
kernel bug: the face arrangement is not a subdivision: a cycle of f36's arrangement does not turn once
```

The reduction in
`arris-gym/tests/fixtures/regression/cq-filleted-beam-through-bore/`
keeps an extruded I-section, a 2.37-unit fillet on the bottom edges and
one 5.92-unit diameter through bore from the top face. The same error
names `f24` in this reduction. The filleted beam builds before the bore,
and the bore builds if the fillet is omitted. The adjacent `oracle.json`
records CadQuery 2.3.0 and Open CASCADE 7.9.3.0 returning one valid solid
for the exact reduced program.

The consumer checks the desired result in the strict regression
`cq-filleted-beam-through-bore`. The kernel fixture can use a straight
I-section prism, a fillet and a cylindrical through cut.
