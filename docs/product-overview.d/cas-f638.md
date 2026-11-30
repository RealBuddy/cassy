## Core Concepts

An approved merge that is held while its merge candidate is still being prepared continues by itself when preparation finishes. The existing approval is reused when it still covers the prepared candidate, so no new review starts; a candidate whose target change touched the delivery gets its automatic review without a supervisor retry. The supervisor is woken for the landing or a failure, not for the hold.

An approved delivery whose tip is already in its target branch counts as landed, even when it was merged outside Cassy (for example, through the PR merge queue) after the target changed one of its files. It closes on an ordinary task close, and a reconcile merge reuses the approval instead of starting another review.
