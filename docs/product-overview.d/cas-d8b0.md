## Core Concepts

Concurrency-risk deliveries and deliveries without a matching scoped-proof receipt previously refused close. Close now records a warning and a counted G-76 or G-79 fact for each missing receipt, and continues through the remaining delivery checks. Integration CI owns the proof.
