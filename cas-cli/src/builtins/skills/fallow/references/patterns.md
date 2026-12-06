# Fallow: Common Workflow Patterns & Recipes

Step-by-step workflows for common fallow usage scenarios.

---

## Table of Contents

- [Duplication Threshold CI Gate](#duplication-threshold-ci-gate)

---

### GitHub Actions: Using the Official Action

```yaml
- uses: fallow-rs/fallow@v2
  with:
    command: dead-code
    fail-on-issues: true
    changed-since: main
```

### GitHub Actions: With Health Score

```yaml
- uses: fallow-rs/fallow@v2
  with:
    score: true
    changed-since: main
```

Computes a health score (0-100 with letter grade) in combined mode and enables the health delta header in PR comments.

### GitHub Actions: Inline PR Annotations (No Advanced Security)

The official action supports inline PR annotations via GitHub workflow commands. This does not require Advanced Security (unlike SARIF upload) and works on any GitHub plan.

```yaml
- uses: fallow-rs/fallow@v2
  with:
    command: dead-code
    changed-since: main
    annotations: true
    max-annotations: 50   # default: 50, limits annotation count
```

Annotations appear as inline warnings on the PR diff. They work with all commands (`dead-code`, `dupes`, `health`, and the default combined mode). The `max-annotations` input prevents annotation flooding on large projects.

### GitLab CI: Manual (Without Template)

```yaml
fallow:
  image: node:20-slim
  script:
    - npx fallow dead-code --fail-on-issues --quiet --format json > fallow-results.json
  artifacts:
    paths:
      - fallow-results.json
```

---

## Duplication Threshold CI Gate

Enforce a maximum duplication percentage.

### Step 1: Measure current duplication

```bash
fallow dupes --format json --quiet
```

Check `duplication_percentage` in the JSON output.

### Step 2: Set threshold slightly above current

If current duplication is 3.8%, set threshold to 5%:

```bash
fallow dupes --format json --quiet --threshold 5
```

Exits with code 1 if duplication exceeds 5%.

### Step 3: Tighten over time

As you reduce duplication, lower the threshold.

### Cross-directory only

To ignore duplication within the same directory (local helpers, similar test files):

```bash
fallow dupes --format json --quiet --threshold 5 --skip-local
```

---

### Step 6: Run project tests

After auto-fix, always run the project's test suite to verify nothing broke.

---

### If the trace shows it IS used

The export might be consumed through a pattern fallow can't resolve (fully dynamic import, reflection). Add a suppression:

```typescript
// fallow-ignore-next-line unused-export
export const dynamicallyUsed = createHandler();
```

### If the trace shows it's NOT used

The export is genuinely unused. Consider removing it or marking it as intentionally kept:

```typescript
// fallow-ignore-next-line unused-export
export const publicApi = createWidget();  // Used by external consumers
```

---

### Step 2: Prioritize cleanup

Focus on findings that are BOTH dead code and duplicated:

- Unused files containing duplicate code → delete the file entirely
- Unused exports that are clones of other exports → remove the duplicate

---
