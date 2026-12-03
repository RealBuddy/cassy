### Fixed — Factory guards

- **Two machines no longer break each other's read-only production login** — Was:
  every Cassy root created the same `cas_readonly` role on a project's production
  branch, so a second machine's (or a fresh clone's) provisioning re-keyed its
  password and the first root's recorded login failed with "password
  authentication failed". Now: each root makes its own `cas_readonly_<tag>` role
  (a tag of the machine and the root), so both keep a working login, and the
  worker database hook accepts exactly that role shape and nothing broader. A
  root that already recorded a login on the shared `cas_readonly` role (4.71.0)
  is treated as having none, so its next supervisor call makes the per-root login.
