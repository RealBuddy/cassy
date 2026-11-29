## Core Concepts

### Deliveries and releases

New standalone tasks target main. Lane CI and pre-merge verification protect each delivery; the GitHub merge queue proves the landing tree with the full suite. Release preparation creates a version-bump PR from green main, and the publication workflow tags and publishes its landing. A supervisor migration retargets open legacy train children to main with an audit note and supersedes the train epics. Release freezes, successor trains and automatic train cuts are retired.
