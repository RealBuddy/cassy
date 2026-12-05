# Commander project cards: comparison and pick

Audience: the operator, choosing which concept to build.
Drawn in [the concepts page](2026-12-05-project-card-concepts.html); every state and its seat in each concept is in [the inventory](2026-12-05-project-card-states.md).

**Pick: B · Lanes.** An install, an outage and a hub restart are facts about a machine. Lanes is the only concept that gives the machine a place on the card, so each of them is said once.

**Was:** at 9:03 AM during the 4.75.0 install the cassy card, as rebuilt from the code, carries three amber outlines and a red count; marks like these sat on the cards for about eight minutes. **Now, in all three concepts:** the same minute carries no amber and no red.

## The three, side by side

Heights are the cassy card (three supervisors, two machines) at 347px wide, measured headless from the concepts page.

| Question | A · Ledger | B · Lanes | C · Briefing |
| --- | --- | --- | --- |
| Where state lives | Four fixed columns; values change in place | On the machine line; rows keep only what is theirs | One sentence per card, chosen by priority |
| Where an update is stated | Build column of each row, plus one caption | The machine line, once per machine | One line above all the cards |
| Card height, normal (today 219px) | 250px | 237px | 201px |
| Card height, mid-update (today 295px) | 330px | 256px | 217px, plus the line above the cards |
| Machine offline | Each of its rows says Offline and when | One machine line says it; its rows turn quiet | The sentence says it |
| Which supervisor is behind | Readable at any time | A word on the row during the update | Not shown until a reload is overdue |
| New wording to keep true | Column heads and one caption | Six machine-line phrases | A sentence for every combination of states |
| Weakest point | Tallest card, and tightest at phone width | One extra line per machine | Hides which machine a problem is on |

## Why not the other two

- **Ledger** answers every question at any time, and pays for it on every ordinary day: it is the tallest of the three in every scenario, and at rail width its four columns leave the supervisor's name the least room.
- **Briefing** is the calmest, and the shortest on a normal day, but it only works while its sentences are right. Each new state needs a new sentence and a place in the priority order, and a wrong sentence is worse than a wrong pill.

## What Lanes should take from them

- From Briefing: one line above all the cards when an update spans more than one project, so the operator reads it once and not once per card.
- Already shared by all three, and worth shipping first without any new layout: a supervisor that is reloading during an install is never labelled "Build unverified", and the blocked count is never red.

## Cost and open questions

- **One new fact from the hub:** when the binary was installed on each machine. The hub already reads that file time to tell builds apart (`cas-cli/src/factory_binary_skew.rs:397-401`) and does not publish it. Without it the update window starts at the first reload Commander sees, a minute or two late.
- **Commander:** group rows by machine in `hub-web/src/project-navigation.ts`, drop the machine name and the build pill from the row, and add the machine-line phrases. `hub-web/DESIGN.md` gains the rule that machine facts sit on the machine line.
- **Open:** the length of the update window (proposed 15 minutes; December 5 took eight), and what a project with one supervisor on each of three or more machines should look like, since every lane would then hold one row.

## Next step

Publish the install time from the hub, then build Lanes behind the existing card.

Limits: nothing here was run against a live hub. Today's card is rebuilt from the code at `46f8f1f3ae`, not captured. No effort estimate was made.
