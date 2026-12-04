### Fixed — Commander

- **Reply images named by another path to the artifacts folder now show** — Was: a reply image whose path reached the project's artifacts directory through a different mount path (a bind mount) printed as Markdown text. Now: it shows as an image, since the path is matched to that directory by device and inode.
