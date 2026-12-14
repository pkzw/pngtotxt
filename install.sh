#!/usr/bin/bash

usage () {
    cat << ===EOF=== >&2
Usage: install.sh [PREFIX]

PREFIX	Target directory (default is /usr/local)

===EOF===
    exit 4
}

[ "${1:0:1}" == '-' ] && usage

PREFIX="${1:-/usr/local}"

mkdir -pv "${PREFIX}" || exit 4

TEMPDIR=$(mktemp -d) && (\
cargo install --path . --root "${TEMPDIR}" && \
sudo cp -vr "${TEMPDIR}/"* "${PREFIX}" ) && \
rm -rfv "${TEMPDIR}"
