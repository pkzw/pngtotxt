#!/usr/bin/bash

usage () {
    cat << ===EOF=== >&2
Usage: uninstall.sh [PREFIX]

PREFIX	Target directory (default is /usr/local)

===EOF===
    exit 4
}

[ "${1:0:1}" == '-' ] && usage

PREFIX="${1:-/usr/local}"

sudo rm -fv "${PREFIX}/bin/pngtotxt"
