#!/usr/bin/env bash
# Main-push and merge-queue suite archive on a soundwave heavy slot with a
# hosted takeover (cas-dab7, cas-4d76). Both modes read the heavy job's state for this run
# attempt from the Actions API and fail toward the hosted build.
#
#   late   heavy job, first step: skip=true when the slot picked the job up
#          too late to finish before the hosted takeover deadline.
#   adopt  hosted archive job: wait for the heavy job and print adopted=true
#          only when it succeeded and the run holds the archive. A job still
#          queued after HEAVY_PICKUP_SECONDS, unfinished after
#          HEAVY_TOTAL_SECONDS (both from its creation), or ending any other
#          way prints adopted=false and the hosted job builds the archive.
set -euo pipefail

mode="${1:-}"
: "${GITHUB_REPOSITORY:?}" "${GITHUB_RUN_ID:?}" "${GITHUB_RUN_ATTEMPT:?}" "${GITHUB_OUTPUT:?}"
export HEAVY_JOB='Fast Validation — suite archive build (heavy slot)'
artifact='fast-validation-suite-archive'
# cas-4d76: every main push routes here, so an offline or busy slot costs
# this wait before the hosted build starts; a live slot picks up in seconds.
pickup_seconds="${HEAVY_PICKUP_SECONDS:-120}"
total_seconds="${HEAVY_TOTAL_SECONDS:-600}"
poll_seconds="${HEAVY_POLL_SECONDS:-10}"
# A pickup this close to the takeover deadline cannot finish before it.
late_seconds=$((pickup_seconds - 30))

# Prints "status|conclusion|created_at" for the heavy job, or nothing. A
# merge-queue run calls ci.yml, which prefixes the name ("Merge queue proof / ").
heavy_state() {
    gh api --paginate \
        "repos/$GITHUB_REPOSITORY/actions/runs/$GITHUB_RUN_ID/attempts/$GITHUB_RUN_ATTEMPT/jobs?per_page=100" \
        | jq -r '.jobs[] | select(.name == env.HEAVY_JOB or (.name | endswith(" / " + env.HEAVY_JOB)))
                 | [.status, (.conclusion // ""), .created_at] | join("|")' \
        | head -n 1
}

archive_present() {
    gh api "repos/$GITHUB_REPOSITORY/actions/runs/$GITHUB_RUN_ID/artifacts?name=$artifact" \
        | jq -e '.total_count > 0' >/dev/null
}

age_of() { echo $(( $(date -u +%s) - $(date -u -d "$1" +%s) )); }

case "$mode" in
    late)
        state="$(heavy_state)" || state=''
        IFS='|' read -r _ _ created <<<"$state"
        if [[ -z "$created" ]]; then
            echo "::warning title=heavy archive::job state unreadable; leaving the archive to the hosted job"
            echo 'skip=true' >>"$GITHUB_OUTPUT"
            exit 0
        fi
        waited="$(age_of "$created")"
        if (( waited >= late_seconds )); then
            echo "::notice title=heavy archive::picked up after ${waited}s; the hosted job builds the archive"
            echo 'skip=true' >>"$GITHUB_OUTPUT"
        else
            echo "heavy slot picked up after ${waited}s"
            echo 'skip=false' >>"$GITHUB_OUTPUT"
        fi
        ;;
    adopt)
        started="$(date -u +%s)"
        while :; do
            state="$(heavy_state)" || state=''
            IFS='|' read -r status conclusion created <<<"$state"
            if [[ -n "$created" ]]; then age="$(age_of "$created")"; else age=$(( $(date -u +%s) - started )); fi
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
                    (( age < total_seconds )) || reason="heavy job unfinished after ${age}s"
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
        echo 'usage: heavy-suite-archive.sh late|adopt' >&2
        exit 2
        ;;
esac
