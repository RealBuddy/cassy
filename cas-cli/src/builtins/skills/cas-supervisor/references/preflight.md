# Unified factory preflight

If replacement is needed, ask the operator to install the intended clean build
and use the harness's MCP reconnect control, which keeps every worker running;
then confirm the Cassy tools are back and rerun preflight. Never restart
`cas serve` from the active MCP session, and do not exit for a new session:
that stops every worker ([supervisor restart](worker-recovery.md#supervisor-restart)).
