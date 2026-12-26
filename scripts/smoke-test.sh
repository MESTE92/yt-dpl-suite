#!/usr/bin/env bash
# Startet die gebaute App, wartet auf die Einrichtung und prüft, dass sie weiterläuft.
# Aufruf: scripts/smoke-test.sh <Rust-Ziel>
set -euo pipefail

target="$1"
output="smoke-test"
program="src-tauri/target/$target/release/yt-dpl-suite"
identifier="io.github.meste92.ytdplsuite"
mkdir -p "$output"

take_photo() {
  case "$RUNNER_OS" in
    Linux) import -window root "$output/$1.png" ;;
    macOS) screencapture -x "$output/$1.png" ;;
    Windows)
      powershell -NoProfile -Command "
        Add-Type -AssemblyName System.Windows.Forms, System.Drawing
        \$area = [System.Windows.Forms.SystemInformation]::VirtualScreen
        \$bitmap = New-Object System.Drawing.Bitmap \$area.Width, \$area.Height
        [System.Drawing.Graphics]::FromImage(\$bitmap).CopyFromScreen(\$area.Location, [System.Drawing.Point]::Empty, \$area.Size)
        \$bitmap.Save('$output/$1.png')"
      ;;
  esac
}

case "$RUNNER_OS" in
  Linux)
    data="$HOME/.local/share/$identifier"
    Xvfb :99 -screen 0 1400x900x24 &
    export DISPLAY=:99
    # Ohne Bildschirm bricht GTK sofort ab, deshalb erst auf ihn warten.
    for _ in $(seq 50); do
      [ -S /tmp/.X11-unix/X99 ] && break
      sleep 0.2
    done
    ;;
  macOS) data="$HOME/Library/Application Support/$identifier" ;;
  Windows)
    data="$(cygpath "$LOCALAPPDATA")/$identifier"
    program="$program.exe"
    ;;
esac

"$program" &
app=$!
sleep 10
take_photo start || echo "Kein Foto möglich"

# Vorinstallierte Programme werden benutzt, fehlende landen im Ordner „bin“.
for _ in $(seq 60); do
  kill -0 "$app" || { echo "Die App hat sich beendet"; exit 1; }
  if [ -f "$data/bin/installed.json" ] && grep -q ffmpeg "$data/bin/installed.json"; then break; fi
  sleep 5
done
sleep 5
take_photo ready || echo "Kein Foto möglich"
ls -la "$data" "$data/bin" || true
cat "$data/bin/installed.json" || true
kill -0 "$app"
kill "$app" || true
echo "Die App läuft."
