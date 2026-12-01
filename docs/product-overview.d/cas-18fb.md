## Core Concepts

A macOS Claude worker's sandbox denies loopback ports. A worker holding a task labelled `qa`, `qa-pass` or `qa-walk` is launched with loopback binding so a live QA walk can serve and reach the build under test; the next task's relaunch drops it. The real harness account homes stay read-only.
