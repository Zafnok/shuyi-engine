#!/usr/bin/env bash
# Ticket 3587's measurement, removed before merging.
exec /usr/bin/time -a -o "$RUNNER_TEMP/peaks.txt" -f '%M KiB %e s %C' "$@"
