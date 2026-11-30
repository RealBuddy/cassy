## Core Concepts

### Retiring legacy release trains

Train retirement fetches origin/main and each train branch before checking local and remote train commits. If either train tip contains unlanded commits, the result names the train, commit count and child task IDs and asks the supervisor to land the train through the merge queue before retrying. A failed check leaves that train and its children unchanged and reports the error. Landed trains can retire independently. Release-train configuration changes once all open trains retire.
