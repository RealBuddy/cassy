### Fixed — Release

- **Release assembly keeps one heading per subsection** — Was: product-overview fragments that opened with the same `###` heading each wrote it again, so the assembled overview repeated "Factory build routing" three times and failed the markdown lint on every branch that merged main. Now: the assembly puts a fragment's text under the `###` heading its section already has, so each heading appears once, and the three repeats on main are merged into one.
