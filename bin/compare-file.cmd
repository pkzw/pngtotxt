REM === run and check result ===
echo "Running: '$1' '$2' | diff -u '$2' -" >&2
("%%1" "%%2" | fc "%%3" '-')
exit %ERRORLEVEL%
