#!/bin/sh
echo "Running: cat '$2' | '$1' - | diff -u '$3'" >&2
cat "$2" | "$1" '-' | diff -u "$3" '-'
exit $?
