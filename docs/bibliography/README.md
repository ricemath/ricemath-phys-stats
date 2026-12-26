# Bibliography register

Every public function shows its sources and its method. The register is three files and a folder:

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book,
  standard, report, dataset, web, code), `authors` (list), `title`, `year`, and when they exist `container`,
  `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`. `checked` is where the publication data were
  checked and the date, or "no". It proves the data, not that the work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`. `["Type::*"]`
  covers the plain accessors of a type. Keys: `kind`, `method` (`docs/methods/<module>.md#<heading>`), `refs`
  (a list of `{work, locator, read, via, role}`) and `note`. `read` is `direct`, `via` (then `via` is the key of
  the work that was read) or `none`. `role` is formula, algorithm, constants, range or see-also.
- `kind` is published, textbook, derived, definition, algorithm, constants or same-as. A same-as entry has
  `of` (the plain function) and no refs.
- `docs/methods/<module>.md`: one `##` section for each function that is not same-as: what it calculates, the
  equation with symbols and units, the steps that the code does, the valid range and errors, and the source or
  the derivation. A definition or derivation starts a line with `Definition:` or `Derivation:`.
- `docs/missing-citations.txt`: `name<TAB>reason` for each function that is not complete.
  `first-gaps.txt` holds the names at the start; it only gets shorter. `modules.txt` lists the modules in scope.

A function is complete when it is definition or derived with the definition or the derivation in its section;
or another kind with one ref that has a locator and `read` direct or via; or same-as a complete function.
Fitted coefficients cannot be derived. A work that nobody read has `read = "none"` and `locator = "missing"`.
A spec citation of a publication has `work: <key>`, and its `read` may not say more than the register.

`python3 -I tools/bibliography.py --write` makes `works.bib`, `docs/pages/bibliography.md`, the `# References`
part of each rustdoc, the Sources line of each function in `docs/pages/functions.md` and one README line.
`--check` fails with the name and what to write; it runs in `tools/gate.sh`.
