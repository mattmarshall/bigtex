# Shared by the tests that compare what a program wrote with master files
# from somewhere else. A test writes down every difference, and that list must
# be, byte for byte, the list kept beside the test. So nothing may differ that
# is not written there.

bin() { case "$1" in /*) echo "$1" ;; *) echo "$PWD/$1" ;; esac; }

failed=0

# record LIST NAME MASTER OURS: add the differences in one file to LIST.
record() {
    echo "== $2" >> "$1"
    diff "$3" "$4" >> "$1" || true
}

# same NAME MASTER OURS: no difference is allowed.
same() {
    if diff "$2" "$3" > one.diff; then
        echo "ok      $1"
    else
        echo "DIFFERS $1"
        head -40 one.diff
        failed=1
    fi
}

# checksums LIST: the files that LIST names here have the checksums it gives.
checksums() {
    local sha256=(sha256sum)
    if ! command -v sha256sum > /dev/null; then sha256=(shasum -a 256); fi
    "${sha256[@]}" -c "$1" || failed=1
}

# listed NAME EXPECTED LIST: the differences found are the ones expected.
listed() {
    if diff "$2" "$3" > one.diff; then
        echo "ok      $1"
    else
        echo "DIFFERS $1: '<' is expected and missing, '>' is new"
        head -80 one.diff
        failed=1
    fi
    # To write the list again after a change that is meant to move it, set
    # UPDATE_EXPECTED to the directory the list is kept in and read what changed.
    if [ -n "${UPDATE_EXPECTED:-}" ]; then cp "$3" "$UPDATE_EXPECTED/$(basename "$2")"; fi
}
