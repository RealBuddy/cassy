#!/usr/bin/env bash
# Main-push, factory-push, release-PR and merge-queue suite archive on a
# soundwave heavy slot with a hosted takeover (cas-dab7, cas-4d76, cas-ceca,
# cas-3169). A release PR counts as a main push below. Every mode reads
# job state from the Actions API and fails toward the hosted build, so no run
# waits on the slot.
#
#   route  ci-diff: print archive-mode=self-hosted only when no other main-push,
#          release-PR, factory-push (or, with SELF_HOSTED_ENABLED=local, merge-queue) run
#          holds a heavy job that is queued, waiting or running. A busy slot or
#          an unreadable API routes this run hosted, so the slot never queues a
#          backlog and the newest idle-time push is the one it builds. A main
#          or queue run ignores factory holders: it routes to the slot with
#          heavy-pickup-seconds=$yield_pickup_seconds, the time a factory
#          build needs to yield.
#   build  heavy job: run $BUILD. On a factory ref, stop it and print
#          yielded=true as soon as a main or queue heavy job waits for the
#          slot; this run's hosted job then builds the archive.
#   late   heavy job, first step: skip=true when the slot picked the job up
#          HEAVY_PICKUP_SECONDS or more after it was queued; the hosted job
#          has already taken over by then.
#   adopt  hosted archive job: print adopted=true only when the heavy job
#          succeeded and the run holds the archive. A job not picked up within
#          HEAVY_PICKUP_SECONDS (busy or offline slot), unfinished after
#          HEAVY_TOTAL_SECONDS (both from its creation), or ending any other
#          way prints adopted=false and the hosted job builds the archive.
set -euo pipefail

mode="${1:-}"
: "${GITHUB_REPOSITORY:?}" "${GITHUB_RUN_ID:?}" "${GITHUB_OUTPUT:?}"
export HEAVY_JOB='Fast Validation — suite archive build (heavy slot)'
artifact='fast-validation-suite-archive'
# cas-4d76: a live idle slot picks up in seconds, and the hosted job's own
# checkout outlasts this grace, so a busy or offline slot costs no wait.
pickup_seconds="${HEAVY_PICKUP_SECONDS:-15}"
total_seconds="${HEAVY_TOTAL_SECONDS:-600}"
poll_seconds="${HEAVY_POLL_SECONDS:-10}"
yield_pickup_seconds=60

# Selects the heavy job; a merge-queue run calls ci.yml, which prefixes the
# name ("Merge queue proof / ").
heavy_filter='select(.name == env.HEAVY_JOB or (.name | endswith(" / " + env.HEAVY_JOB)))'

# Prints "status|conclusion|created_at|started_at" for this run attempt's
# heavy job, or nothing.
heavy_state() {
    gh api --paginate \
        "repos/$GITHUB_REPOSITORY/actions/runs/$GITHUB_RUN_ID/attempts/${GITHUB_RUN_ATTEMPT:?}/jobs?per_page=100" \
        | jq -r ".jobs[] | $heavy_filter
                 | [.status, (.conclusion // \"\"), .created_at, (.started_at // \"\")] | join(\"|\")" \
        | head -n 1
}

archive_present() {
    gh api "repos/$GITHUB_REPOSITORY/actions/runs/$GITHUB_RUN_ID/artifacts?name=$artifact" \
        | jq -e '.total_count > 0' >/dev/null
}

epoch() { date -u -d "$1" +%s; }
age_of() { echo $(( $(date -u +%s) - $(epoch "$1") )); }

# Prints "<main|factory> <run id> <heavy job status>" for every other active
# main-push, release-PR, factory-push or (with SELF_HOSTED_ENABLED=local) merge-queue run
# whose heavy job has not completed. Returns 1 when the API cannot say.
slot_holders() {
    local lists runs id kind jobs
    lists="$(gh api "repos/$GITHUB_REPOSITORY/actions/runs?event=push&status=in_progress&per_page=100")" || return 1
    lists+="$(gh api "repos/$GITHUB_REPOSITORY/actions/runs?event=pull_request&status=in_progress&per_page=100")" || return 1
    if [[ "${SELF_HOSTED_ENABLED:-}" == local ]]; then
        lists+="$(gh api "repos/$GITHUB_REPOSITORY/actions/runs?event=merge_group&status=in_progress&per_page=100")" || return 1
    fi
    runs="$(jq -rs --arg self "$GITHUB_RUN_ID" '[.[].workflow_runs[] | select((.id | tostring) != $self)
        | if .event == "merge_group" or .head_branch == "main"
              or (.event == "pull_request" and ((.head_branch // "") | startswith("release/v"))) then "main \(.id)"
          elif ((.head_branch // "") | startswith("factory/")) then "factory \(.id)"
          else empty end] | .[]' <<<"$lists")" || return 1
    while read -r kind id; do
        [[ -n "$id" ]] || continue
        jobs="$(gh api --paginate "repos/$GITHUB_REPOSITORY/actions/runs/$id/jobs?filter=latest&per_page=100")" || return 1
        jq -rs --arg run "$kind $id" "[.[].jobs[] | $heavy_filter | select(.status != \"completed\")][0]
            | select(.) | \"\\(\$run) \\(.status)\"" <<<"$jobs" || return 1
    done <<<"$runs"
}

case "$mode" in
    route)
        factory=false
        [[ "${GITHUB_REF:-}" == refs/heads/factory/* ]] && factory=true
        if ! holders="$(slot_holders)"; then
            busy='active runs unreadable'
        elif "$factory"; then
            busy="$(head -n 1 <<<"$holders")"
        else
            busy="$(grep -m 1 '^main ' <<<"$holders" || true)"
        fi
        if [[ -n "$busy" ]]; then
            echo "::notice title=heavy archive route::heavy slot busy ($busy); building on the hosted runner"
            echo 'archive-mode=hosted' >>"$GITHUB_OUTPUT"
        elif [[ -n "$holders" ]]; then
            echo "a factory build holds the heavy slot and yields; routing the suite archive there"
            echo 'archive-mode=self-hosted' >>"$GITHUB_OUTPUT"
            echo "heavy-pickup-seconds=$yield_pickup_seconds" >>"$GITHUB_OUTPUT"
        else
            echo 'heavy slot idle; routing the suite archive there'
            echo 'archive-mode=self-hosted' >>"$GITHUB_OUTPUT"
        fi
        ;;
    build)
        : "${BUILD:?}"
        if [[ "${GITHUB_REF:-}" != refs/heads/factory/* ]]; then
            exec bash --noprofile --norc -eo pipefail -c "$BUILD"
        fi
        setsid bash --noprofile --norc -eo pipefail -c "$BUILD" &
        build_pid=$!
        elapsed=0
        while kill -0 "$build_pid" 2>/dev/null; do
            sleep 1
            (( ++elapsed % poll_seconds == 0 )) && kill -0 "$build_pid" 2>/dev/null || continue
            # A waiting main or queue heavy job takes the slot; an unreadable
            # API keeps building.
            waiting="$(slot_holders 2>/dev/null | grep -m 1 -E '^main [0-9]+ (queued|waiting|pending|requested)$' || true)"
            if [[ -n "$waiting" ]]; then
                kill -TERM -- "-$build_pid" 2>/dev/null || true
                wait "$build_pid" || true
                echo "::notice title=heavy archive::yielded the heavy slot to $waiting; the hosted job builds this archive"
                echo 'yielded=true' >>"$GITHUB_OUTPUT"
                exit 0
            fi
        done
        wait "$build_pid"
        ;;
    late)
        state="$(heavy_state)" || state=''
        IFS='|' read -r _ _ created started <<<"$state"
        if [[ -z "$created" || -z "$started" ]]; then
            echo "::warning title=heavy archive::job state unreadable; leaving the archive to the hosted job"
            echo 'skip=true' >>"$GITHUB_OUTPUT"
            exit 0
        fi
        waited=$(( $(epoch "$started") - $(epoch "$created") ))
        if (( waited >= pickup_seconds )); then
            echo "::notice title=heavy archive::picked up after ${waited}s; the hosted job builds the archive"
            echo 'skip=true' >>"$GITHUB_OUTPUT"
        else
            echo "heavy slot picked up after ${waited}s"
            echo 'skip=false' >>"$GITHUB_OUTPUT"
        fi
        ;;
    adopt)
        begun="$(date -u +%s)"
        while :; do
            state="$(heavy_state)" || state=''
            IFS='|' read -r status conclusion created started <<<"$state"
            if [[ -n "$created" ]]; then age="$(age_of "$created")"; else age=$(( $(date -u +%s) - begun )); fi
            reason=''
            case "$status" in
                completed)
                    if [[ "$conclusion" == success ]] && archive_present; then
                        echo "adopted the heavy-slot archive ${age}s after the job was queued"
                        echo 'adopted=true' >>"$GITHUB_OUTPUT"
                        exit 0
                    fi
                    reason="heavy job ended ${conclusion:-without a conclusion} without the archive"
                    ;;
                in_progress)
                    # The same pickup test as `late`: a late pickup skips its build.
                    if [[ -n "$started" ]] && (( $(epoch "$started") - $(epoch "$created") >= pickup_seconds )); then
                        reason="heavy job picked up late"
                    elif (( age >= total_seconds )); then
                        reason="heavy job unfinished after ${age}s"
                    fi
                    ;;
                *)
                    (( age < pickup_seconds )) || reason="heavy job ${status:-unreadable} after ${age}s"
                    ;;
            esac
            if [[ -n "$reason" ]]; then
                echo "::warning title=heavy archive takeover::$reason; building on the hosted runner"
                echo 'adopted=false' >>"$GITHUB_OUTPUT"
                exit 0
            fi
            sleep "$poll_seconds"
        done
        ;;
    *)
        echo 'usage: heavy-suite-archive.sh route|build|late|adopt' >&2
        exit 2
        ;;
esac
