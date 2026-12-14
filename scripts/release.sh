#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

# This script only ever releases THIS repository (shuiyind/reader-next).
# The remote guard below refuses to run against any clone whose push
# target is not this repo, so a release can never leak to an upstream fork.
EXPECTED_REPO="shuiyind/reader-next"
REMOTE="${RELEASE_REMOTE:-origin}"

DOCKER_REPO="${DOCKER_REPO:-ghcr.io/shuiyind/reader-next}"
BUMP_MODE="patch"
INPUT_VERSION=""
FINISH_MODE=0

usage() {
  cat <<'USAGE'
Usage:
  ./scripts/release.sh [vX.Y.Z|X.Y.Z|--major|--minor|--patch]  prepare a release
  ./scripts/release.sh --finish [vX.Y.Z]                       tag & publish after the release PR merged

prepare (default):
  - Computes the version from the latest git tag (or takes it as argument).
  - Bumps Cargo.toml, Cargo.lock, frontend and tests/e2e version fields.
    Cargo.lock is synced so Docker's `cargo build --locked` keeps working.
  - Creates branch chore/release-vX.Y.Z, pushes it and opens a draft PR.
  - No local builds: images are built by CI from the pushed tag.

finish:
  - Verifies main is up to date with the remote and version files match.
  - Creates the annotated tag, pushes it (triggers the Docker publish
    workflow) and creates the GitHub release with auto-generated notes.
  - Safe to re-run: existing tags/releases are skipped, not duplicated.

Environment:
  RELEASE_REMOTE  remote to push to (default: origin; must resolve to
                  shuiyind/reader-next or the script aborts)
  DOCKER_REPO     image repo shown in the final summary
USAGE
}

for arg in "$@"; do
  case "$arg" in
    --finish) FINISH_MODE=1 ;;
    --major) BUMP_MODE="major" ;;
    --minor) BUMP_MODE="minor" ;;
    --patch) BUMP_MODE="patch" ;;
    -h|--help) usage; exit 0 ;;
    v*|[0-9]*.[0-9]*.[0-9]*) INPUT_VERSION="$arg" ;;
    *)
      echo "Unknown argument: $arg" >&2
      usage
      exit 1
      ;;
  esac
done

require_cmd() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "Missing required command: $1" >&2
    exit 1
  fi
}

require_cmd git
require_cmd gh
require_cmd node
require_cmd awk
require_cmd sed

check_remote() {
  local url
  url="$(git remote get-url "$REMOTE" 2>/dev/null || true)"
  if [[ "$url" != *"$EXPECTED_REPO"* ]]; then
    echo "Refusing to run: remote '$REMOTE' points to '${url:-<missing>}'," >&2
    echo "expected a URL containing '$EXPECTED_REPO'." >&2
    echo "This repo only releases to its own fork; set RELEASE_REMOTE if needed." >&2
    exit 1
  fi
}

check_clean_tree() {
  if ! git diff --quiet || ! git diff --cached --quiet; then
    echo "Working tree is not clean. Commit/stash changes first." >&2
    exit 1
  fi
  if [[ -n "$(git ls-files --others --exclude-standard)" ]]; then
    echo "Untracked files exist. Clean them first." >&2
    exit 1
  fi
}

check_gh_auth() {
  if ! gh auth status >/dev/null 2>&1; then
    echo "GitHub CLI is not authenticated. Run: gh auth login" >&2
    exit 1
  fi
}

normalize_version() {
  local raw="$1"
  raw="${raw#v}"
  if [[ ! "$raw" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "Invalid version: $1" >&2
    exit 1
  fi
  echo "$raw"
}

# Print the crate name from the [package] section of Cargo.toml.
crate_name() {
  awk '/^\[package\]/{inp=1;next} /^\[/{inp=0} inp && /^name[[:space:]]*=/ {print; exit}' Cargo.toml \
    | sed 's/.*"\(.*\)".*/\1/'
}

# Print the version from the [package] section of Cargo.toml.
current_cargo_version() {
  awk '/^\[package\]/{inp=1;next} /^\[/{inp=0} inp && /^version[[:space:]]*=/ {print; exit}' Cargo.toml \
    | sed 's/.*"\(.*\)".*/\1/'
}

update_cargo_version() {
  local version="$1"
  local tmp
  tmp="$(mktemp)"
  awk -v ver="$version" '
    BEGIN { in_pkg=0; done=0 }
    /^\[package\]/ { in_pkg=1; print; next }
    /^\[/ && $0 !~ /^\[package\]/ { in_pkg=0 }
    in_pkg && !done && /^version[[:space:]]*=/ {
      print "version = \"" ver "\""
      done=1
      next
    }
    { print }
  ' Cargo.toml > "$tmp"
  mv "$tmp" Cargo.toml
}

# Sync the root package version in Cargo.lock so `cargo build --locked`
# (used by the Dockerfile) does not fail after a version bump.
sync_cargo_lock() {
  local version="$1" crate tmp
  crate="$(crate_name)"
  tmp="$(mktemp)"
  awk -v crate="$crate" -v ver="$version" '
    { print }
    $0 == "name = \"" crate "\"" {
      if ((getline nxt) > 0) {
        if (nxt ~ /^version = "/) {
          sub(/^version = ".*"$/, "version = \"" ver "\"", nxt)
        }
        print nxt
      }
    }
  ' Cargo.lock > "$tmp"
  mv "$tmp" Cargo.lock
  if ! grep -A1 "^name = \"$crate\"$" Cargo.lock | grep -q "^version = \"$version\"$"; then
    echo "Failed to sync Cargo.lock root version for $crate" >&2
    exit 1
  fi
}

# Bump version fields in a package directory, preserving line endings.
bump_pkg_version() {
  local dir="$1" version="$2"
  [[ -f "$dir/package.json" ]] || return 0
  (
    cd "$ROOT_DIR/$dir"
    RELEASE_VERSION="$version" node -e '
      const fs = require("fs");
      const ver = process.env.RELEASE_VERSION;
      for (const f of ["package.json", "package-lock.json"]) {
        if (!fs.existsSync(f)) continue;
        const orig = fs.readFileSync(f, "utf8");
        const j = JSON.parse(orig);
        j.version = ver;
        if (j.packages && j.packages[""]) j.packages[""].version = ver;
        const eol = orig.includes("\r\n") ? "\r\n" : "\n";
        fs.writeFileSync(f, JSON.stringify(j, null, 2).replace(/\n/g, eol) + eol);
      }
    '
  )
}

prepare() {
  local latest_tag base major minor patch branch

  latest_tag="$(git tag --list 'v*' | sort -V | tail -1)"
  if [[ -n "$INPUT_VERSION" ]]; then
    SEMVER="$(normalize_version "$INPUT_VERSION")"
  else
    base="${latest_tag#v}"
    if [[ -z "$base" || ! "$base" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
      base="$(current_cargo_version)"
    fi
    if [[ ! "$base" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
      echo "Cannot derive a version: latest tag '${latest_tag}' and Cargo.toml are both unusable." >&2
      exit 1
    fi
    IFS='.' read -r major minor patch <<<"$base"
    case "$BUMP_MODE" in
      major) SEMVER="$((major + 1)).0.0" ;;
      minor) SEMVER="${major}.$((minor + 1)).0" ;;
      patch) SEMVER="${major}.${minor}.$((patch + 1))" ;;
      *)
        echo "Invalid bump mode: $BUMP_MODE" >&2
        exit 1
        ;;
    esac
  fi
  TAG="v${SEMVER}"
  branch="chore/release-${TAG}"

  if [[ "$(git branch --show-current)" != "main" ]]; then
    echo "prepare must run on main (currently on $(git branch --show-current))." >&2
    exit 1
  fi
  check_clean_tree
  check_gh_auth
  check_remote

  if git rev-parse -q --verify "refs/tags/${TAG}" >/dev/null; then
    echo "Tag ${TAG} already exists locally." >&2
    exit 1
  fi
  if git ls-remote --tags "$REMOTE" "refs/tags/${TAG}" | grep -q .; then
    echo "Tag ${TAG} already exists on ${REMOTE}." >&2
    exit 1
  fi
  if gh release view "$TAG" --repo "$EXPECTED_REPO" >/dev/null 2>&1; then
    echo "GitHub release ${TAG} already exists." >&2
    exit 1
  fi
  if git rev-parse -q --verify "refs/heads/${branch}" >/dev/null; then
    echo "Local branch ${branch} already exists; delete it or finish that release." >&2
    exit 1
  fi

  git switch -c "$branch"

  update_cargo_version "$SEMVER"
  sync_cargo_lock "$SEMVER"
  bump_pkg_version frontend "$SEMVER"
  bump_pkg_version tests/e2e "$SEMVER"

  git add Cargo.toml Cargo.lock \
    frontend/package.json frontend/package-lock.json \
    tests/e2e/package.json tests/e2e/package-lock.json
  if git diff --cached --quiet; then
    echo "Version files already at ${TAG}; nothing to prepare." >&2
    git switch main
    git branch -D "$branch" >/dev/null
    exit 1
  fi
  git commit -m "chore(release): ${TAG}"
  git push -u "$REMOTE" "$branch"

  gh pr create --repo "$EXPECTED_REPO" --draft \
    --title "chore(release): ${TAG}" \
    --body "Version bump to ${TAG}: Cargo.toml, Cargo.lock, frontend, tests/e2e.

After CI is green and this PR is merged:
  git switch main && git pull --ff-only ${REMOTE} main
  ./scripts/release.sh --finish ${TAG}

Pushing the tag triggers the Docker publish workflow (${DOCKER_REPO})."

  echo ""
  echo "Prepared ${TAG} on branch ${branch}; draft PR opened."
  echo "Next: review the PR, wait for CI, merge it, then run:"
  echo "  ./scripts/release.sh --finish ${TAG}"
}

finish() {
  local cargo_ver behind ahead

  if [[ "$(git branch --show-current)" != "main" ]]; then
    echo "finish must run on main (currently on $(git branch --show-current))." >&2
    exit 1
  fi
  check_clean_tree
  check_gh_auth
  check_remote

  if [[ -z "$INPUT_VERSION" ]]; then
    INPUT_VERSION="$(current_cargo_version)"
    echo "No version given; using the version from Cargo.toml: ${INPUT_VERSION}"
  fi
  SEMVER="$(normalize_version "$INPUT_VERSION")"
  TAG="v${SEMVER}"

  cargo_ver="$(current_cargo_version)"
  if [[ "$cargo_ver" != "$SEMVER" ]]; then
    echo "Cargo.toml says ${cargo_ver}, expected ${SEMVER}." >&2
    echo "Merge the release PR (or bump the versions) before finishing." >&2
    exit 1
  fi

  git fetch "$REMOTE" main
  behind="$(git rev-list --count "main..${REMOTE}/main")"
  ahead="$(git rev-list --count "${REMOTE}/main..main")"
  if [[ "$behind" != "0" ]]; then
    echo "main is behind ${REMOTE}/main by ${behind} commit(s)." >&2
    echo "Run: git pull --ff-only ${REMOTE} main" >&2
    exit 1
  fi
  if [[ "$ahead" != "0" ]]; then
    echo "main has ${ahead} unpushed commit(s); push or reset them first." >&2
    exit 1
  fi

  if git rev-parse -q --verify "refs/tags/${TAG}" >/dev/null; then
    echo "Local tag ${TAG} already exists; pushing it."
  else
    git tag -a "$TAG" -m "$TAG"
    echo "Created tag ${TAG}."
  fi
  if git ls-remote --tags "$REMOTE" "refs/tags/${TAG}" | grep -q .; then
    echo "Tag ${TAG} already on ${REMOTE}; skipping push."
  else
    git push "$REMOTE" "$TAG"
  fi

  if gh release view "$TAG" --repo "$EXPECTED_REPO" >/dev/null 2>&1; then
    echo "GitHub release ${TAG} already exists; skipping creation."
  else
    gh release create "$TAG" --repo "$EXPECTED_REPO" --title "$TAG" --generate-notes
  fi

  echo ""
  echo "Release ${TAG} done."
  echo "GitHub release: https://github.com/${EXPECTED_REPO}/releases/tag/${TAG}"
  echo "Docker publish workflow builds (watch it under Actions):"
  echo "  ${DOCKER_REPO}:${TAG}"
  echo "  ${DOCKER_REPO}:${SEMVER}"
  echo "  ${DOCKER_REPO}:${SEMVER%.*}"
  echo "  ${DOCKER_REPO}:latest"
}

if [[ "$FINISH_MODE" -eq 1 ]]; then
  finish
else
  prepare
fi
