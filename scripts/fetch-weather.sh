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

url="https://api.open-meteo.com/v1/forecast?latitude=$latitude&longitude=$longitude"
# `current` is what the sky is doing; `hourly` is what it is about to do, so a
# scene can darken before the shower instead of after it.
url="$url&current=wind_speed_10m,wind_gusts_10m,cloud_cover,temperature_2m,precipitation,relative_humidity_2m,surface_pressure,weather_code"
url="$url&hourly=precipitation,snowfall&forecast_days=1"

weather=$(curl -fsS --max-time 20 "$url") || {
    echo "the weather service did not answer; keeping the old cache" >&2
    exit 1
}

mkdir -p "$(dirname "$cache")"
printf '%s' "$weather" | python3 -c '
import json, sys, time

answer = json.load(sys.stdin)
current = answer["current"]
# The next three hours, from the top of this hour: what is coming, not what is
# here. Open-Meteo answers in local time and starts at midnight.
hourly = answer["hourly"]
now = time.localtime()
start = now.tm_hour
soon = max(hourly["precipitation"][start:start + 4] or [0.0])
print("# written by scripts/fetch-weather.sh")
print(f"fetched = {int(time.time())}")
for key, field in (
    ("wind_kmh", "wind_speed_10m"),
    ("gust_kmh", "wind_gusts_10m"),
    ("cloud_pct", "cloud_cover"),
    ("temp_c", "temperature_2m"),
    ("rain_mm", "precipitation"),
    ("humidity_pct", "relative_humidity_2m"),
    ("pressure_hpa", "surface_pressure"),
    ("code", "weather_code"),
):
    print("%s = %s" % (key, current.get(field, 0)))
print("rain_soon_mm = %s" % soon)
print("snow_cm = %s" % max(hourly["snowfall"][start:start + 4] or [0.0]))
' > "$cache.new"

mv "$cache.new" "$cache"
echo "weather cached: $cache"
