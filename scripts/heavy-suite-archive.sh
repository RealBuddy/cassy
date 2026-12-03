#!/usr/bin/env bash
# Main-push and merge-queue suite archive on a soundwave heavy slot with a
# hosted takeover (cas-dab7, cas-4d76). Every mode reads job state from the
# Actions API and fails toward the hosted build, so no run waits on the slot.
#
#   route  ci-diff: print archive-mode=self-hosted only when no other main-push
#          (or, with SELF_HOSTED_ENABLED=local, merge-queue) run holds a heavy
#          job that is queued, waiting or running. A busy slot or an
#          unreadable API routes this run hosted, so the slot never queues a
#          backlog and the newest idle-time push is the one it builds.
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

# Exit 0 when another active run holds a heavy job that has not completed,
# or when the API cannot say (fail toward hosted).
slot_busy() {
    local lists runs id jobs rc
    lists="$(gh api "repos/$GITHUB_REPOSITORY/actions/runs?event=push&branch=main&status=in_progress&per_page=100")" \
        || { echo 'active runs unreadable'; return 0; }
    if [[ "${SELF_HOSTED_ENABLED:-}" == local ]]; then
        lists+="$(gh api "repos/$GITHUB_REPOSITORY/actions/runs?event=merge_group&status=in_progress&per_page=100")" \
            || { echo 'active runs unreadable'; return 0; }
    fi
    runs="$(jq -rs --arg self "$GITHUB_RUN_ID" \
        '[.[].workflow_runs[] | select((.id | tostring) != $self)] | sort_by(.created_at) | .[].id' <<<"$lists")" \
        || { echo 'active runs unreadable'; return 0; }
    for id in $runs; do
        jobs="$(gh api --paginate "repos/$GITHUB_REPOSITORY/actions/runs/$id/jobs?filter=latest&per_page=100")" \
            || { echo "jobs of run $id unreadable"; return 0; }
        rc=0
        jq -es "[.[].jobs[] | $heavy_filter | select(.status != \"completed\")] | length > 0" <<<"$jobs" >/dev/null || rc=$?
        case "$rc" in
            0) echo "heavy slot busy with run $id"; return 0 ;;
            1) ;;
            *) echo "jobs of run $id unreadable"; return 0 ;;
        esac
    done
    return 1
}

case "$mode" in
    route)
        if ! busy="$(slot_busy 2>&1)"; then
            echo 'heavy slot idle; routing the suite archive there'
            echo 'archive-mode=self-hosted' >>"$GITHUB_OUTPUT"
        else
            echo "::notice title=heavy archive route::${busy##*$'\n'}; building on the hosted runner"
            echo 'archive-mode=hosted' >>"$GITHUB_OUTPUT"
        fi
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
        echo 'usage: heavy-suite-archive.sh route|late|adopt' >&2
        exit 2
        ;;
esac
