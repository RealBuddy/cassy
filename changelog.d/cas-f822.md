### Fixed — Task close

- **Close accepts a delivery merged onto a newer main** — Was: a verified delivery that Cassy merged after main had moved, with generated bundles rebuilt on both sides, was refused with "not contained" and could not close. Now: close accepts the clean merge of the same source when its source effect, generated output aside, equals the verified candidate's; a landing with any other effect still refuses.
