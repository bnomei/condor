#!/usr/bin/env bash
set -euo pipefail

if [[ $# -eq 0 ]]; then
    echo "usage: $0 command [argument ...]" >&2
    exit 64
fi

repository_root="$(CDPATH= cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
lock_directory="${repository_root}/target/condor/locks"
lock_file="${lock_directory}/continuous-capture.lock"
mkdir -p "${lock_directory}"

if command -v flock >/dev/null 2>&1; then
    exec flock "${lock_file}" "$@"
fi

if command -v lockf >/dev/null 2>&1; then
    exec lockf -k "${lock_file}" "$@"
fi

# Portable fallback for systems without flock(1) or lockf(1). The mainstream
# Linux and BSD/macOS paths above release kernel locks automatically if the
# wrapper is interrupted.
fallback_lock="${lock_file}.d"
while ! mkdir "${fallback_lock}" 2>/dev/null; do
    sleep 1
done
trap 'rmdir "${fallback_lock}"' EXIT INT TERM HUP

"$@"
