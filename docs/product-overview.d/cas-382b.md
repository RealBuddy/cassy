## Core Concepts

The factory daemon keeps worker panes and task leases alive if the supervisor harness exits on its own. Reattach to the same factory with `cas attach <session>` to start a replacement supervisor without interrupting worker writes or losing their checkout bindings.
