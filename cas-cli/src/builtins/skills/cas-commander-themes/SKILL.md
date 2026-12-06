---
name: cas-commander-themes
description: Use when the operator asks to restyle Commander (colours, corners, shadow, motion) or a supervisor wants a mood theme; drives the `theme` tool. Not for editing Strata or DESIGN.md.
metadata:
  managed_by: cas
---

# Commander themes

A theme is a closed set of Strata token values, never CSS. Code solves every colour for contrast, you see rendered captures before anything changes, and every paired browser repaints live. Selectors, fonts, layout, status colours and keyframes are not themeable; do not look for a way in.

Any session can `read` and `preview`. Supervisors and interactive sessions can `set` and `revert`. A factory worker gets `role_refused`, so ask the supervisor.

## Change the theme

1. `theme action=read`. Done when you can name `current` (with its author and intent), `owner`, `mood_themes` and the `vocabulary`. The vocabulary carries the bounds and an example spec; where it differs from this file, it wins.
2. Write a spec shaped like the vocabulary `example`. `name` and `seeds` are required; add `roles`, `radius`, `shadow` or `motion` only for what the request needs, because the solver derives the rest.
3. `theme action=preview spec={...}`. Done when you hold a `preview_id` and have looked at all four captures (desktop and phone, light and dark), not only the report. The solver guarantees contrast, not taste: check that the mood reads, and that the amber needs-you card still stands out.
4. Adjust and preview again until the captures are right. Previews are not rate limited, so iterate here; one adjustment is normal.
5. `theme action=set preview_id=<id> intent=requested` (or `mood`, see below). Done when the result names the new `revision`. A raw spec is refused, and a preview older than 30 minutes expires.
6. Tell the operator in one line what is now current and how to undo it.

`set` also takes `history_id=<id>` (an earlier theme from `read`) or `colourway=<key>` (a built-in), each with an intent and no preview.

## Spec bounds

| Field | Bound |
| --- | --- |
| `name` | 1 to 40 characters, one line |
| `seeds.canvas`, `seeds.accent` | `#RRGGBB`. An accent with chroma 0.05 or more may not have an OKLCH hue from 45 to 100 degrees: amber means needs-you |
| `roles.light`, `roles.dark` | overrides of `canvas mark surface sunken line edge ink ink2 off action on-action link select you on-you`; each is a starting point the solver moves for contrast and lists in `adjusted` |
| `radius` | `container` 8 to 20, `control` 4 to 12, `tag` 2 to 8, strictly container > control > tag |
| `shadow` | `none`, `soft`, `standard`, `firm` |
| `motion` | `pace` `still`, `brisk` or `standard`; `easing` `standard` or `gentle`; `effects` only `crossfade`. Reduced motion always wins |

## Requested or mood

`intent` is your claim. It is recorded in history and shown to the operator beside your name, so the honest label is the only useful one.

- `requested`: the operator asked for this change in the conversation. It makes the operator the owner, so later mood sets are refused until they press Hand back to supervisors in Appearance.
- `mood`: your own initiative, to reflect the session. It needs all three: `mood_themes` is on in `read` (the operator's opt-in), `owner` is `open`, and `next_mood_set_at` is empty or past (one mood set per five minutes). Preview first, as for any set.

A mood refusal is final for now. Keep the current theme, wait out `retry_at`, and do not ask the operator to change a setting for your mood.

## Undo

`theme action=revert` goes back one step, and a second revert redoes it; `to=default` applies the default colourway. When the operator says undo, go back or put it back, revert at once, with no preview.

The operator has their own routes: Revert on the Commander header chip or Appearance sheet, Ctrl+Alt+0 (Cmd+Option+0 on macOS) for the default, and `cas theme read` and `cas theme revert [--to default]` in a terminal.

## Refusals

| Code | Fix |
| --- | --- |
| `preview_required` | Preview the spec and set from its `preview_id`; an id this machine never made lands here too |
| `preview_expired` | Preview again; the id was over 30 minutes old |
| `contrast_unsolvable` | The refusal names the pairs. Drop the `roles` overrides on them first, then change the seeds, and preview again |
| `accent_reserved_hue` | Pick an accent outside the amber band, or one with chroma under 0.05 |
| `out_of_bounds` | The message names the field. Also raised for no `intent`, more than one of `preview_id`, `history_id`, `colourway`, or an unknown id |
| `role_refused` | You are a worker; ask the supervisor to set or revert |
| `mood_themes_off` | The operator has not opted in; leave the theme alone |
| `operator_holds_theme` | The operator chose the current theme; mood waits for Hand back |
| `mood_rate_limited` | Wait until `retry_at` |
| `hub_state_unwritable` | Nothing was saved. The machine's theme folder cannot be written; tell the operator |

A preview without captures is not a refusal: its `captures_unavailable` names the cause and a `fix` (a headless browser, or `CAS_THEME_BROWSER`). Apply the fix and preview again. Set unseen only for a requested change, and say you could not see it. A set that reports `hub_running: false` is saved and shows when Commander next connects.
