#!/usr/bin/env bash
# The permission to tap a hosted macOS runner's sound (ticket 3348). macOS lets a
# process tap what others play only with the person's leave, asked once: without it, a
# Core Audio tap gives silence and no error, and on a runner no one is there to answer.
# The system asks it of the process it holds responsible for the recorder, the runner's
# agent, so this grants that process the audio capture service in both permission
# databases (TCC), as the runner image grants it the microphone. They can be written
# because System Integrity Protection is off on a runner; this refuses a Mac where it
# is on. It runs in CI only, as `install-endpoint.ps1` does on Windows.
#
#   bash tools/sound-parity/grant-tap.sh

set -euo pipefail

if ! csrutil status | grep -q 'disabled'; then
  echo "grant-tap: System Integrity Protection is on, so this is no runner: a person grants a recorder in System Settings"
  exit 1
fi
# `launchctl procinfo` names the process responsible for this shell: the runner's agent,
# whose permission the recorder, started below it, is asked under.
responsible=$(sudo launchctl procinfo $$ | awk -F' = ' '$1 ~ /responsible path/ { print $2; exit }')
if [ -z "$responsible" ]; then
  echo "grant-tap: launchctl names no process responsible for this shell"
  exit 1
fi
for db in "$HOME/Library/Application Support/com.apple.TCC/TCC.db" "/Library/Application Support/com.apple.TCC/TCC.db"; do
  # A path's grant (client type 1), allowed (2) by the system's own setting (4).
  sudo sqlite3 "$db" "INSERT OR REPLACE INTO access (service, client, client_type, auth_value, auth_reason, auth_version, indirect_object_identifier, flags) VALUES ('kTCCServiceAudioCapture', '$responsible', 1, 2, 4, 1, 'UNUSED', 0);"
done
# The permission daemons read the databases again when they start again.
sudo killall tccd || true
killall tccd || true
echo "grant-tap: $responsible may tap the system's sound"
