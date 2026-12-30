#!/bin/sh
# Refreshes the weather cache the wallpaper reads: wind, cloud, temperature and
# rain for the place set in $XDG_CONFIG_HOME/ondine/ambience.conf.
#
# Nothing in Ondine opens a socket, so this script is what talks to the sky. Run
# it from a systemd timer or a cron job; anything older than two hours is ignored
# by the daemon, so a forgotten timer degrades to no weather instead of wrong
# weather.
#
#   https://api.open-meteo.com needs no key, and the URL can be swapped for any
#   service that answers in the same shape.
set -eu

config="${XDG_CONFIG_HOME:-$HOME/.config}/ondine/ambience.conf"
cache="${XDG_CACHE_HOME:-$HOME/.cache}/ondine/weather.conf"

if [ ! -f "$config" ]; then
    echo "no $config: write latitude and longitude first" >&2
    exit 1
fi

latitude=$(sed -n 's/^ *latitude *= *//p' "$config" | head -1)
longitude=$(sed -n 's/^ *longitude *= *//p' "$config" | head -1)
if [ -z "$latitude" ] || [ -z "$longitude" ]; then
    echo "both latitude and longitude are needed in $config" >&2
    exit 1
fi

url="https://api.open-meteo.com/v1/forecast?latitude=$latitude&longitude=$longitude&current=wind_speed_10m,cloud_cover,temperature_2m,precipitation"

weather=$(curl -fsS --max-time 20 "$url") || {
    echo "the weather service did not answer; keeping the old cache" >&2
    exit 1
}

mkdir -p "$(dirname "$cache")"
printf '%s' "$weather" | python3 -c '
import json, sys, time

current = json.load(sys.stdin)["current"]
print("# written by scripts/fetch-weather.sh")
print(f"fetched = {int(time.time())}")
for key, field in (
    ("wind_kmh", "wind_speed_10m"),
    ("cloud_pct", "cloud_cover"),
    ("temp_c", "temperature_2m"),
    ("rain_mm", "precipitation"),
):
    print("%s = %s" % (key, current[field]))
' > "$cache.new"

mv "$cache.new" "$cache"
echo "weather cached: $cache"
