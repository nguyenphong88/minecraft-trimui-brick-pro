#!/bin/sh
set -u
APP=$(CDPATH= cd -P -- "$(dirname -- "$0")" && pwd) || exit 1
cd "$APP" || exit 1
mkdir -p "$APP/logs" "$APP/data" || exit 1
LOG="$APP/logs/runtime.log"
if [ -f "$LOG" ]; then mv -f "$LOG" "$APP/logs/runtime.previous.log"; fi
exec >>"$LOG" 2>&1
printf 'BrickRust 0.37.0 ALPHA - native voxel prototype\n'
date
uname -a
if [ -r /proc/device-tree/model ]; then tr -d '\000' </proc/device-tree/model; printf '\n'; fi
case "$(uname -m)" in aarch64|arm64) ;; *) echo 'ERROR: requires Linux ARM64'; exit 64;; esac
if [ ! -e /lib/ld-linux-aarch64.so.1 ]; then echo 'ERROR: missing ARM64 glibc loader'; exit 65; fi
if [ ! -r /usr/trimui/lib/libSDL2-2.0.so.0 ] && [ ! -r /usr/lib/libSDL2-2.0.so.0 ]; then echo 'ERROR: Stock SDL2 not found'; exit 66; fi
export LD_LIBRARY_PATH="/usr/trimui/lib:/usr/lib:/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export SDL_AUDIODRIVER="${SDL_AUDIODRIVER:-alsa}"
export SDL_VIDEODRIVER="${SDL_VIDEODRIVER:-mali}"
export BRICKRUST_LOCK="$APP/data/session.lock"
if [ ! -e "$APP/input.cfg" ]; then cp "$APP/input.default.cfg" "$APP/input.cfg" || exit 67; fi
chmod +x "$APP/bin/brickrust" "$APP/bin/brickrust-supervisor" || exit 67
if [ "${1:-}" = '--check' ]; then
 "$APP/bin/brickrust" --version
 code=$?
 echo "BRICKRUST_DEPENDENCY_CHECK_EXIT=$code"
 exit "$code"
fi
if [ "$#" -ne 0 ]; then echo 'ERROR: launcher supports only --check'; exit 64; fi
if [ -f "$APP/mute.flag" ]; then
 exec "$APP/bin/brickrust-supervisor" "$APP/bin/brickrust" --data-dir "$APP/data" --input-config "$APP/input.cfg" --mute
fi
exec "$APP/bin/brickrust-supervisor" "$APP/bin/brickrust" --data-dir "$APP/data" --input-config "$APP/input.cfg"
