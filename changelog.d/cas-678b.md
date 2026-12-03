### Fixed — Factory workspace guard

- **A listed write root admits a copy however the shell spells it** — Was:
  `cp report.md notes.md "$HOME/Downloads/"` was refused as file creation in
  `~/Downloads`, though the same refusal listed `~/Downloads` as an effective
  create, edit and delete root; only the `~/Downloads/` and literal-path
  spellings passed. Now: a destination spelled with `$HOME`, `${HOME}` or a
  variable counts as the same existing folder, and `mkdir -p` of a listed root
  that already exists is accepted. A folder that is not a root stays refused.
