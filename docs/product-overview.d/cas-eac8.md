## Core Concepts

When a Claude or Codex supervisor approaches its context limit, Cassy waits for an idle boundary, saves the lane handoff and restarts only the supervisor session. The new session resumes from that handoff without an operator prompt. Workers and their leases stay in place, and the new session loads the installed Cassy build.
