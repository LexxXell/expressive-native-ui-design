#!/usr/bin/env bash
# An invisible X11 desktop for looking at an application without touching the user's own (Linux).
#
# Usage: private-display.sh start [WIDTHxHEIGHT]   the display and a window manager
#        private-display.sh run COMMAND...         the application, in an empty home directory
#        private-display.sh pid                    its process number, for measure.py
#        private-display.sh shot FILE.png          a picture of the whole display
#        private-display.sh stop                   ends everything started here, and nothing else
#
# Needs Xvfb, xwd and a window manager such as openbox; XVFB and WM name other executables. Without a
# window manager there is no minimizing and no title bar. PRIVATE_DISPLAY chooses the display (:87).
# Xvfb draws in software: judge appearance here, and measure performance with a real graphics driver.
set -euo pipefail

display=${PRIVATE_DISPLAY:-:87}
state=${TMPDIR:-/tmp}/private-display-$(id -u)${display}
home=$state/home
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)

# Nothing of the user's session: no settings, no message bus, no second monitor.
isolated=(env -i PATH="$PATH" LANG=C.UTF-8 DISPLAY="$display" XDG_SESSION_TYPE=x11 HOME="$home"
    XDG_RUNTIME_DIR="$state/run" XDG_CONFIG_HOME="$home/.config" XDG_STATE_HOME="$home/.local/state"
    XDG_DATA_HOME="$home/.local/share" XDG_CACHE_HOME="$home/.cache"
    DBUS_SESSION_BUS_ADDRESS=unix:path=/nonexistent DBUS_SYSTEM_BUS_ADDRESS=unix:path=/nonexistent)

background() { # NAME COMMAND...
    local name=$1
    shift
    setsid "$@" > "$state/$name.log" 2>&1 < /dev/null &
    echo $! > "$state/$name.pid"
}

end() { # NAME
    [[ -f "$state/$1.pid" ]] || return 0
    kill "$(cat "$state/$1.pid")" 2> /dev/null || true
    rm -f "$state/$1.pid"
}

case ${1:-} in
    start)
        mkdir -p "$home" "$state/run"
        chmod 700 "$state" "$state/run"
        background display "${XVFB:-Xvfb}" "$display" -screen 0 "${2:-1600x1200}x24" -nolisten tcp
        sleep 1.5
        background manager "${isolated[@]}" "${WM:-openbox}"
        sleep 1
        ;;
    run)
        shift
        end application
        background application "${isolated[@]}" "$@"
        ;;
    pid) cat "$state/application.pid" ;;
    shot) DISPLAY=$display xwd -silent -root | python3 "$here/xwd2png.py" "$2" ;;
    stop)
        end application
        end manager
        end display
        ;;
    *)
        sed -n '2,13p' "$0" >&2
        exit 2
        ;;
esac
