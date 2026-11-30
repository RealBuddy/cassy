## Core Concepts

Worker recycle validates package-local runs against the worker's private checkout and checks that checkout's build lease before stopping it. A run from a different checkout does not authorize a recycle.
