### Added — Skills

- **`cas-fixy` guides an agent from key to write-back** — Was: connecting a project to Fixy meant knowing which `cas fixy` commands exist, how the key must be saved and what a 401, 403, 409 or 429 means. Now: the builtin `cas-fixy` skill installs in every project and walks through saving `FIXY_API_KEY` once through the Commander secret card, mapping the project to its Fixy project by name or `fixy.project`, `cas fixy sync`, what writes back (status, close note) and `cas fixy attach` for a SOW report, with a fix for each failure.
