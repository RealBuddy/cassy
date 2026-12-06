# Accounting entries

A bookkeeping entry is a journal grid, including in CPA briefs. These are presentation and
verification rules; they do not decide an account classification or advise a posting.

## The entry block

- Conditions, variants and recommendations go below the memo; each distinct variant gets its own
  small grid.
- Carry forward and diff dollar figures elsewhere in the report too; the journal checker covers
  grids.

## Validate while rendering

Write the report Markdown first, inserting the validated Markdown grids; use the same saved model
for its static HTML grids. Copy the memo, caveats, provenance and revision changes too. These are
fragments for the report, not replacements for its verdict, brief, source Markdown or visual QA.
No content depends on JavaScript when the reader opens the HTML.

Use this CSS in the report's design language; do not encode debit/credit meaning by color:

```css
.journal-grid { width: 100%; border-collapse: collapse; }
.journal-grid th { text-align: left; }
.journal-grid td, .journal-grid thead th:not(:first-child) {
  text-align: right; font-variant-numeric: tabular-nums;
}
.journal-grid .credit th { padding-inline-start: 1.5rem; }
.journal-grid tfoot { font-weight: 700; border-top: 2px solid var(--line-strong); }
```

## Before and after: simple and compound entries

Sources: [OpenStax, journal entries](https://openstax.org/books/principles-financial-accounting/pages/3-5-use-journal-entries-to-record-transactions-and-post-to-t-accounts),
[Intuit's Account API (`Id` and `AcctNum`)](https://developer.intuit.com/app/developer/qbo/docs/api/accounting/all-entities/account).
