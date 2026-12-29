#!/bin/sh
# Pull, rebuild and reinstall Ondine from the checkout this file lives in.
#
#   ./scripts/update.sh               update the current branch
#   ./scripts/update.sh --dry-run     print the steps instead of running them
#   ./scripts/update.sh --branch main update that branch first
#
# makepkg packages commits, not the working tree, so local edits are set aside
# around the pull and left uncommitted afterwards.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
DRY=0
BRANCH=
STASHED=0

while [ $# -gt 0 ]; do
    case $1 in
        --dry-run) DRY=1 ;;
        --branch)
            [ $# -ge 2 ] || { echo "--branch needs a name" >&2; exit 2; }
            BRANCH=$2
            shift
            ;;
        -h | --help) sed -n '2,9p' "$0"; exit 0 ;;
        *) echo "unknown option: $1 (try --help)" >&2; exit 2 ;;
    esac
    shift
done

run() {
    if [ "$DRY" = 1 ]; then
        printf 'would run: %s\n' "$*"
        return 0
    fi
    printf '\n==> %s\n' "$*"
    "$@"
}

cd "$ROOT"

if [ -n "$BRANCH" ]; then
    run git checkout "$BRANCH"
fi

# Only tracked changes block a pull; untracked files (a built package, a build
# tree) never do, and stashing them would leave an empty stash to pop.
if ! git diff --quiet || ! git diff --cached --quiet; then
    echo "local changes kept aside for the pull; they stay uncommitted"
    run git stash push --quiet --message "ondine update"
    [ "$DRY" = 1 ] || STASHED=1
fi

run git pull --ff-only

if [ "$STASHED" = 1 ]; then
    if ! git stash pop --quiet; then
        echo "the local changes conflict with the update: they are in 'git stash list'" >&2
        exit 1
    fi
fi

cd "$ROOT/packaging"
# -f because makepkg otherwise reinstalls the package file of a previous build
# when pkgver did not change, which is how an old binary survives an update.
run makepkg -f -si

# Plasma reads the first package it finds, and the per-user copy the README
# suggests for debugging comes before /usr/share. Left in place, it keeps
# showing the page of the day it was installed.
USER_PACKAGE="${XDG_DATA_HOME:-$HOME/.local/share}/plasma/wallpapers/org.ondine.wallpaper"
if [ -d "$USER_PACKAGE" ]; then
    printf '\nnote: %s shadows the packaged copy, and Plasma only reads it.\n' "$USER_PACKAGE" >&2
    printf '      remove it to see the new settings page: rm -rf %s\n' "$USER_PACKAGE" >&2
fi

run systemctl --user restart ondined
run ondine scenes install --force
run ondine install-kwin
run systemctl --user restart plasma-plasmashell

if [ "$DRY" = 1 ]; then
    exit 0
fi

ondine doctor || true
cat <<'MESSAGE'

Updated. Two things a script cannot do for you:

  - KWin keeps the script it loaded in memory: toggle "Ondine focus" off and on
    in System Settings -> Window Management -> KWin Scripts to load the new one.
  - System Settings keeps the wallpaper page it loaded: quit it (kquitapp6
    systemsettings) and open it again to see the new one.
  - `ondine signals` should now print 17 lines; `ondine scenes` the ten scenes.
MESSAGE
