# Accounting entries in client reports

Use this branch when the report contains bookkeeping entries. It governs presentation and
verification, not account classification or advice about posting.

1. Validate before writing report output; use the installed validator, not a browser balance check:

   ```bash
   python3 <cas-html-reports-dir>/scripts/accounting-journals.py <entries.json> --format json > <journal-check.json>
   ```

   Render Markdown/HTML fragments from that same saved model with the validator's
   `--format markdown|html --output <file>` modes; do not retype amounts.
2. Put the short memo, conditions, variants and recommendations below each grid.
3. Reconcile figures outside the grids too, including totals; the journal validator covers grid
   amounts.
