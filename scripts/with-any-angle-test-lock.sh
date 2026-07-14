#!/bin/sh
# Serialize the memory-intensive any-angle lane across separate `just` runs.
# nextest test groups only coordinate within one runner process.
set -eu

lock_dir="${CONDOR_ANY_ANGLE_TEST_LOCK_DIR:-target/.condor-any-angle-test.lock}"
wait_for_lock="${CONDOR_ANY_ANGLE_TEST_LOCK_WAIT:-0}"
mkdir -p "$(dirname "$lock_dir")"

while ! mkdir "$lock_dir" 2>/dev/null; do
    owner=""
    if [ -r "$lock_dir/pid" ]; then
        IFS= read -r owner < "$lock_dir/pid" || true
    fi

    # A killed runner cannot execute its cleanup trap. Only recover a lock when
    # its recorded owner no longer exists; never interrupt a live test run.
    if [ -n "$owner" ] && ! kill -0 "$owner" 2>/dev/null; then
        rm -f "$lock_dir/pid"
        rmdir "$lock_dir" 2>/dev/null || true
        continue
    fi

    if [ "$wait_for_lock" != "1" ]; then
        if [ -n "$owner" ]; then
            printf '%s\n' "any-angle test lane is busy (lock owner pid $owner); not waiting. Set CONDOR_ANY_ANGLE_TEST_LOCK_WAIT=1 to wait explicitly." >&2
        else
            printf '%s\n' "any-angle test lane is busy (lock $lock_dir); not waiting. Set CONDOR_ANY_ANGLE_TEST_LOCK_WAIT=1 to wait explicitly." >&2
        fi
        exit 1
    fi

    sleep 1
done

printf '%s\n' "$$" > "$lock_dir/pid"

cleanup() {
    rm -f "$lock_dir/pid"
    rmdir "$lock_dir" 2>/dev/null || true
}

trap 'cleanup; exit 130' INT TERM HUP

set +e
"$@"
status=$?
set -e
cleanup
exit "$status"
