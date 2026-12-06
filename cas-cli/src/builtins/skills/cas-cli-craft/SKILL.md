---
name: cas-cli-craft
description: Use when designing or critiquing what a CLI or TUI prints for a person — status screens, doctor reports, tables, progress, errors, receipts, the human side of `--json`. HTML surfaces belong to cas-ui-craft.
metadata:
  managed_by: cas
---

# CLI craft

Terminal output is finished when a reader gets the verdict from the first two lines, can act
from one copyable command, and nothing wraps, clips, or disappears on a light or dark screen.

## Steps

1. **Write the concept brief before touching the renderer.** Create
   `<command>.brief.md` beside the source (or under `docs/design/cli/`) using
   [references/concept-brief.md](references/concept-brief.md). Done when all five fields hold a
   sentence specific to this command, and the *machine output* field names the `--json` shape.
2. **Order the output by the hierarchy.** Verdict line, then grouped rows, then remedies as one
   command each, then receipts and timing last; details only under `--verbose`. Done when the
   first two lines alone answer "is it fine, and what do I do". The full rules are in
   [references/output-contract.md](references/output-contract.md).
3. **Colour only the marks, from the semantic set.** Success, warning, error, info, muted —
   nothing else carries meaning, and every meaning is also carried by a glyph or word. The target
   `DESIGN.md` ([DESIGN.md first](../design-spec/references/design-md-first.md)) sets the voice
   of every word and names the product. The verdict word is bold in the terminal's default
   foreground, as is all body text.
4. **Fit 80 columns; use 120 for breathing room, never for content.** State units once in the
   header.
5. **Shape every error and warning as name → cause → one remedy.** Three parts, one screen line
   each where possible, never a paragraph; the remedy is a command the reader can paste. Repeated
   findings collapse to one row with a count. Done when no warning exceeds three lines.
6. **Run the gate and critique.** Run the gate (command in
   [the rubric](references/critique-rubric.md)), score the output with that rubric, and paste the
   receipt line and the score table into the brief under `## Critique`. Done when hierarchy, fit,
   and craft are each ≥ 4.
7. **Commit brief, renderer, captures, and snapshot tests together.** Name the snapshot rows in
   the commit message. Done when one commit carries all of them.

## The first two lines

Line one is the verdict: one glyph, one word a reader can repeat ("healthy", "2 warnings",
"failed"), and the one number that justifies it. Line two is either the single remedy or the
first group heading. A reader who stops here has not been misled; everything below is evidence.

## Exemplars

Each carries its brief, the render at 80 columns, annotations on every decision, and its
rubric scores.

- [references/exemplars/status-screen.md](references/exemplars/status-screen.md) — a factory
  session status: verdict, three grouped rows, one next action.
- [references/exemplars/doctor-report.md](references/exemplars/doctor-report.md) — a checks
  report: collapsed healthy groups, findings as name → cause → remedy, receipt last.
- [references/exemplars/long-running.md](references/exemplars/long-running.md) — a multi-phase
  command: TTY progress that redraws, piped output that appends, one receipt either way.
- [references/exemplars/before-after.md](references/exemplars/before-after.md) — the same
  doctor output the old way and this way, each scored on the rubric.

## Scope boundaries

`cas-ui-craft` owns HTML and application screens; `cas-html-reports` and `cas-dataviz` own
reports and figures. This skill owns what a terminal shows and what a pipe receives. Renderer
mechanics (a `Formatter`, a theme palette, a `Table` component) belong to the project; this
skill decides what they should produce and whether the result is good enough to ship.
