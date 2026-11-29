## Core Concepts

### Retiring legacy release trains

Train retirement leaves a train and its children unchanged while its local or remote branch contains commits absent from origin/main. The result names the train, commit count and child task IDs and asks the supervisor to land the train through the merge queue before retrying. Landed trains can retire independently; release-train configuration changes only after no open train remains.
