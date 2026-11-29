//! A `while pgrep -f` wait loop warns (cas-5495). `pgrep -f` matches every
//! command line, including the shell that runs the loop, so the loop waits on
//! itself. `cas wait` names the process by PID or reads a log marker instead.
use super::pre_tool::shell_invocations;
use cas_core::hooks::types::HookInput;

pub(super) fn warning(input: &HookInput) -> Option<String> {
    if input.tool_name.as_deref() != Some("Bash") {
        return None;
    }
    let command = input.tool_input.as_ref()?.get("command")?.as_str()?;
    let words: Vec<&str> = command.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').collect();
    let loops = words.contains(&"do") && words.contains(&"done") && (words.contains(&"while") || words.contains(&"until"));
    let full_command_line_search = shell_invocations(command).iter().any(|(name, args)| {
        name == "pgrep"
            && args.iter().any(|arg| arg == "--full" || (arg.starts_with('-') && !arg.starts_with("--") && arg.contains('f')))
    });
    (loops && full_command_line_search).then(|| {
        "⚠️ SELF-MATCHING WAIT LOOP: `pgrep -f` searches every command line, including the shell running this loop, so the loop can wait on itself forever. \
         Wait by PID with `cas wait --pid <pid>` (capture `$!` when you start it), or on a log marker with `cas wait --log <path> --until <regex>`."
            .to_string()
    })
}
