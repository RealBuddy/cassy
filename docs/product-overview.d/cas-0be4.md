## Core Concepts

Linux worker spawns and capped builds use the one-minute memory PSI average for admission, with a ten-second fallback when the one-minute reading is missing. The minimum available memory check applies independently.
