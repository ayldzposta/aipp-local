#!/bin/sh
set -eu
# Disposable namespace; no host mounts exposed inside chroot except static test executable.
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
cc -static -O2 "$(dirname "$0")/probe.c" -o "$root/probe"
mkdir "$root/work"
unshare -Urnm --fork --pid sh -eu -c 'mount --make-rprivate /; mount --bind "$1" "$1"; chroot "$1" /probe' sh "$root"
