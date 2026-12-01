### Fixed — Release reports

- **Verified HTML for reports not yet on main** — Was: the Dev thread got a link to `main` for a report that had not landed there, and any other ref was refused, so the approved HTML was never delivered. Now: `release-report-post.py` attaches the HTML to the Dev thread and writes `release-report.receipt` only after reading the stored file back and finding the exact local bytes; a link is added only when `CAS_RELEASE_TRAIN_REPORT_HTML_REF` or `..._HTML_URL` names `main` or the release tag, and PDF verification is unchanged.
