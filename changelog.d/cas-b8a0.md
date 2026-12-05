### Fixed — Commander

- **Reply images no longer push the thread down when they load** — Was: an inline image in a supervisor reply started as a small placeholder and grew to its real size when the bytes arrived, so the line you were reading moved (133px on desktop, 107px on a phone). Now: the image's box is reserved at a fixed 16:9 before it loads and the image fits inside it, so the text below stays put.
