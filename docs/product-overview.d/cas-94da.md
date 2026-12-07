## Core Concepts

- **Delivery reasons** - Every worker-delivery state change appends a row to the append-only `delivery_reasons` table (reason code, detail, actor, time), in the same transaction as the transition; the CI retry, gate hold, QA walk and landing sites write theirs beside it. A reason holds the delivery until the same task's next row, so `task show` prints a compact `Timeline` of reasons with minutes and the scorecard reports median and p90 minutes per reason plus any transition with no reason row.
