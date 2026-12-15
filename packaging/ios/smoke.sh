#!/bin/bash
set -euo pipefail
archive=$1
family=$2
work=$(mktemp -d)
ditto -x -k "$archive" "$work"
id=$(xcrun simctl list devices available -j | python3 -c '
import json,sys
devices=json.load(sys.stdin)["devices"]
print(next(d["udid"] for runtime,rows in reversed(list(devices.items())) if "iOS-" in runtime
           for d in rows if d["name"].startswith(sys.argv[1])))' "$family")
trap 'xcrun simctl shutdown "$id" || true; rm -r "$work"' EXIT
xcrun simctl bootstatus "$id" -b
xcrun simctl install "$id" "$work/PulseAtlas.app"
bundle=com.github.leoleo-fr.pulse-atlas
pid=$(xcrun simctl launch "$id" "$bundle" | awk '{print $NF}')
sleep 15
xcrun simctl io "$id" screenshot "$family.png"
if ! ps -p "$pid" -o command= | grep -q 'PulseAtlas.app/pulse-atlas'; then
    xcrun simctl spawn "$id" log show --last 1m --predicate 'process == "pulse-atlas"' | tail -100
    exit 1
fi
