#!/bin/sh
echo "Running: '$1' '$2' | diff -u '$2' -" >&2
"$1" "$2" | diff -u "$3" '-'
exit $?
