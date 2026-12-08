#!/usr/bin/env bash
# Release gate before anything is built (add-android-release, spec distribution "Android release tags"):
#   scripts/release/tag-check.sh <tag> <commit-sha>
# 1. the tag is android-v<semver> and equals versionName in apps/android/version.properties;
# 2. the commit has a successful android-native gate run that includes the AC-12 UI journey. Such a run is a
#    workflow_dispatch run with ui_journey=true; android-native.yml marks its run-name with "[ui_journey]". The
#    event is checked too, so a commit message or PR title with the marker does not count (GS_STRICT=1 is set for
#    every run of that workflow).
# Optional git checks, run in the current repository: GS_CHECK_TAG_COMMIT=1 requires refs/tags/<tag> to resolve to
# the commit argument (the checked-out commit is the one that was tagged); GS_CHECK_ON_MAIN=1 requires the commit to
# be an ancestor of origin/main (needs full history and the origin/main ref).
# Env: VERSION_PROPERTIES (default apps/android/version.properties); GITHUB_REPOSITORY and GH_TOKEN for the API;
# GS_GATE_RUNS_JSON: a recorded response of the runs API instead of a call (the self-test).
# Runs API: https://docs.github.com/en/rest/actions/workflow-runs#list-workflow-runs-for-a-workflow
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
tag="${1:?usage: tag-check.sh <tag> <commit-sha>}"
sha="${2:?usage: tag-check.sh <tag> <commit-sha>}"
props="${VERSION_PROPERTIES:-$ROOT/apps/android/version.properties}"

semver='(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-[0-9A-Za-z]+(\.[0-9A-Za-z]+)*)?'
if [[ ! "$tag" =~ ^android-v($semver)$ ]]; then
	echo "tag-check: '$tag' is not an Android version tag; expected android-v<major>.<minor>.<patch>[-prerelease], e.g. android-v0.1.0-alpha.2" >&2
	exit 1
fi
tag_version="${BASH_REMATCH[1]}"
version_name="$(sed -n 's/^versionName=//p' "$props" | head -1)"
if [[ "$tag_version" != "$version_name" ]]; then
	echo "tag-check: tag version '$tag_version' differs from versionName '$version_name' in $props" >&2
	exit 1
fi

if [[ "${GS_CHECK_TAG_COMMIT:-}" == "1" ]]; then
	tag_commit="$(git rev-parse --verify --quiet "refs/tags/$tag^{commit}" || true)"
	if [[ "$tag_commit" != "$sha" ]]; then
		echo "tag-check: tag $tag points at '${tag_commit:-nothing}' but the checked commit is $sha" >&2
		exit 1
	fi
fi
if [[ "${GS_CHECK_ON_MAIN:-}" == "1" ]] && ! git merge-base --is-ancestor "$sha" refs/remotes/origin/main 2>/dev/null; then
	echo "tag-check: commit $sha is not on origin/main; release only commits that were merged to main" >&2
	exit 1
fi

if [[ -n "${GS_GATE_RUNS_JSON:-}" ]]; then
	runs="$(cat "$GS_GATE_RUNS_JSON")"
else
	runs="$(gh api "repos/${GITHUB_REPOSITORY:?GITHUB_REPOSITORY is not set}/actions/workflows/android-native.yml/runs?head_sha=$sha&status=success&per_page=100")"
fi
green="$(jq --arg sha "$sha" '[.workflow_runs[]
	| select(.head_sha == $sha and .conclusion == "success" and .event == "workflow_dispatch"
		and (.display_title | startswith("android-native [ui_journey]: ")))] | length' <<<"$runs")"
if [[ "$green" -lt 1 ]]; then
	cat >&2 <<MSG
tag-check: no successful strict gate run with the UI journey on commit $sha.
Dispatch it on a branch that points at this commit, wait for green, then push the tag again:
  gh workflow run android-native.yml --ref <branch at $sha> -f ui_journey=true -f doze_minutes=2
MSG
	exit 1
fi
echo "tag-check: $tag matches versionName and commit $sha has a green UI-journey gate run"
