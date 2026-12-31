#!/bin/bash
# The same with Neovim, without a screen and with a configuration of its own. Yours is not touched.
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOM="${HOME}/tmp/crust/crustd-test"

mkdir -p "${ROOM}/nvim-home"
before="$(pgrep -c crustd)"
CRUSTD_ROOM="${ROOM}" CRUST_LANG=en NVIM_APPNAME=crustd-test \
    XDG_CONFIG_HOME="${ROOM}/nvim-home/config" XDG_DATA_HOME="${ROOM}/nvim-home/data" \
    XDG_STATE_HOME="${ROOM}/nvim-home/state" XDG_CACHE_HOME="${ROOM}/cache" \
    nvim --headless -u NONE -i NONE -n -l "${HERE}/nvim.lua"
code="$?"
sleep 0.5

if [ "$(pgrep -c crustd)" = "${before}" ]; then
    echo "ok    nvim: nothing is left behind"
else
    echo "FAIL  nvim: a crustd is left behind"
    code=1
fi

exit "${code}"
