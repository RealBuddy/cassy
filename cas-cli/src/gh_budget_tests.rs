//! cas-c24e: calls are counted by caller and class, and one rate-limit
//! response holds every later call off GitHub until the backoff expires.
use super::*;
use crate::bounded_process::{Deadline, run_command};
use crate::test_support::TestEnvGuard;

fn gh(stub: &Path, args: &[&str]) -> Output {
    let mut command = Command::new(stub);
    command.args(args);
    run_command(&mut command, Deadline::after(Duration::from_secs(5)), Duration::from_secs(5)).unwrap()
}

#[cfg(unix)]
#[test]
fn a_rate_limit_backs_off_every_gh_call_and_calls_are_counted_by_caller_cas_c24e() {
    let mut env = TestEnvGuard::temp_home();
    env.set("CAS_TEST_GH_BUDGET", "1");
    let dir = tempfile::tempdir().unwrap();
    let stub = dir.path().join("gh");
    let calls = dir.path().join("calls");
    crate::test_paths::warm_stub(
        &stub,
        &format!(
            "#!/bin/sh\necho \"$1\" >> '{}'\ncase \"$2\" in graphql) echo 'GraphQL: API rate limit already exceeded for user ID 1.' >&2; exit 1 ;; view) echo 'body: our rate limit docs'; echo 'not found' >&2; exit 1 ;; esac\necho '{{}}'\n",
            calls.display()
        ),
    );
    let sent = || std::fs::read_to_string(&calls).unwrap_or_default().lines().count();

    assert!(gh(&stub, &["api", "-X", "GET", "repos/o/r/commits/0123456789abcdef/check-runs", "-F", "per_page=100"]).status.success());
    assert!(!gh(&stub, &["issue", "view", "7"]).status.success());
    assert!(backoff_remaining().is_none(), "only GitHub's refusal on stderr backs off, never a body");
    let query = "query=query($owner:String!){repository(owner:$owner){pullRequests(first:100){nodes{number}}}}";
    assert!(!gh(&stub, &["api", "graphql", "-f", query]).status.success());
    assert!(backoff_remaining().is_some_and(|left| left > Duration::from_secs(60)));

    let held = gh(&stub, &["pr", "list", "--head", "factory/x"]);
    let refusal = backoff_refusal(&held).expect("a held call names the backoff");

    assert_eq!(sent(), 3, "a call during backoff never reaches GitHub");
    assert!(gh(&stub, &["api", "rate_limit"]).status.success(), "the free rate-limit read still runs");

    set_backoff(Duration::ZERO);
    assert!(gh(&stub, &["pr", "list", "--head", "factory/x"]).status.success());
    assert_eq!(sent(), 5);

    let usage = usage(Duration::from_secs(3600), 10);
    assert_eq!((usage.total, usage.graphql, usage.refused), (5, 3, 1));
    let classes: Vec<&str> = usage.top.iter().map(|(_, class, _)| class.as_str()).collect();
    for class in ["api repos/:repo/commits/:id/check-runs", "api graphql repository.pullRequests", "pr list", "api rate_limit"] {
        assert!(classes.contains(&class), "{class} in {classes:?}");
    }
    assert!(usage.top.iter().all(|(caller, _, _)| caller.starts_with("gh_budget_tests.rs:")), "{:?}", usage.top);
}

#[cfg(unix)]
#[test]
fn a_held_call_never_extends_the_backoff_and_a_real_limit_names_its_cause_cas_86d6() {
    let mut env = TestEnvGuard::temp_home();
    env.set("CAS_TEST_GH_BUDGET", "1");
    let dir = tempfile::tempdir().unwrap();
    let stub = dir.path().join("gh");
    let calls = dir.path().join("calls");
    crate::test_paths::warm_stub(
        &stub,
        &format!(
            "#!/bin/sh\necho \"$1\" >> '{}'\ncase \"$1\" in issue) echo 'You have exceeded a secondary rate limit.' >&2; exit 1 ;; api) echo 'API rate limit exceeded for user ID 1.' >&2; exit 1 ;; esac\necho '{{}}'\n",
            calls.display()
        ),
    );
    let sent = || std::fs::read_to_string(&calls).unwrap_or_default().lines().count();

    assert!(!gh(&stub, &["issue", "list"]).status.success());
    let first = backoff_cause().expect("a GitHub limit response names its cause");
    assert_eq!((first.limit, first.class.as_str()), (Limit::Secondary, "issue list"));
    assert!(first.caller.starts_with("gh_budget_tests.rs:"), "{first:?}");
    let until = read_stamp();

    for _ in 0..3 {
        let refusal = backoff_refusal(&gh(&stub, &["pr", "list"])).expect("a held call names the backoff");
        assert!(refusal.contains(&first.caller) && refusal.contains(&first.class), "{refusal}");
    }
    assert_eq!(sent(), 1, "a held call never reaches GitHub");
    assert_eq!(read_stamp(), until, "a held call leaves the deadline alone");
    assert_eq!(backoff_cause().as_ref(), Some(&first));

    set_backoff(Duration::ZERO);
    assert!(!gh(&stub, &["api", "repos/o/r/commits/0123456789abcdef/check-runs"]).status.success());
    let second = backoff_cause().expect("a later limit response is named in its own right");
    assert_eq!((second.limit, second.class.as_str()), (Limit::Core, "api repos/:repo/commits/:id/check-runs"));
    assert_eq!(sent(), 2);

    set_backoff(Duration::from_secs(100));
    assert!(backoff_cause().is_none(), "a stamp written without a cause is not blamed on the last one");
}

/// cas-bd8f, the Dec 3 incident: the CI watch's run list drew a limit, and for
/// the next minutes the merge lookup's `repo view`, a bug filing's `issue list`
/// and the standing check-run reads were all held with it.
#[cfg(unix)]
#[test]
fn a_limit_a_background_poll_trips_holds_background_calls_only_cas_bd8f() {
    let mut env = TestEnvGuard::temp_home();
    env.set("CAS_TEST_GH_BUDGET", "1");
    let dir = tempfile::tempdir().unwrap();
    let stub = dir.path().join("gh");
    let calls = dir.path().join("calls");
    let limited = dir.path().join("limited");
    crate::test_paths::warm_stub(
        &stub,
        &format!(
            "#!/bin/sh\necho \"$1\" >> '{}'\nif [ -e '{}' ]; then echo 'You have exceeded a secondary rate limit.' >&2; exit 1; fi\necho '{{}}'\n",
            calls.display(),
            limited.display()
        ),
    );
    let sent = || std::fs::read_to_string(&calls).unwrap_or_default().lines().count();
    let poll = |args: &[&str]| {
        let _background = background();
        gh(&stub, args)
    };

    std::fs::write(&limited, "").unwrap();
    assert!(!poll(&["api", "repos/o/r/actions/runs"]).status.success());
    assert!(backoff_cause().is_some_and(|cause| cause.background));
    std::fs::remove_file(&limited).unwrap();

    assert!(backoff_refusal(&poll(&["pr", "list"])).is_some(), "a poll stays off GitHub");
    assert_eq!(sent(), 1);
    assert!(gh(&stub, &["repo", "view"]).status.success(), "admission still asks GitHub");
    assert!(gh(&stub, &["issue", "list"]).status.success(), "bug filing still asks GitHub");
    assert_eq!(sent(), 3);
    assert!(backoff_refusal(&poll(&["pr", "list"])).is_some(), "the priority reads did not lift the hold");

    // GitHub's own refusal to a priority call holds everyone: no limit is bypassed.
    std::fs::write(&limited, "").unwrap();
    assert!(!gh(&stub, &["repo", "view"]).status.success());
    std::fs::remove_file(&limited).unwrap();
    assert!(backoff_cause().is_some_and(|cause| !cause.background));
    assert!(backoff_refusal(&gh(&stub, &["repo", "view"])).is_some());
    assert_eq!(sent(), 4, "held calls never reached GitHub");

    // A stamp without a scope (an older binary's) holds everyone too.
    let home = cas_home().unwrap();
    let until = now_secs() + 100;
    std::fs::write(home.join(STAMP), until.to_string()).unwrap();
    std::fs::write(home.join(CAUSE), format!("{until}\t{}\tcore\tapi x\tf.rs:1", now_secs())).unwrap();
    assert!(backoff_refusal(&gh(&stub, &["repo", "view"])).is_some());
    assert_eq!(sent(), 4);
}
