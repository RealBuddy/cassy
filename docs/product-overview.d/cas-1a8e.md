## Core Concepts

Factory delivery classifies queue events as Wake, State or Delete through the public `cas_store::delivery_class` API. Unknown event kinds default to State. State rows remain available by inbox handle without a transport or digest. Required questions, answers, blockers, CI failures, operator messages and time reminders retain delivery. Merge readiness producers share a task/tip boundary; an active automatic review does not reserve its eventual decision wake. Automatic context clears no longer send below-threshold skipped prompts, and retain the existing wake ledger.
