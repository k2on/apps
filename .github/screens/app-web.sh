#!/usr/bin/env bash
# An app's browser screenshots (apps.md, "The wide windows"), the same for
# every app: what is the app's is its <app>/src/demo/shots.json, its `wide`, the
# one walk the desktop's window and the Mac take too. The page nix built at
# the commit (`nix build .#<app>-web`: index.html beside pkg/), served here
# on the loopback, walked in Playwright's Chromium (web-shots.js): the demo
# in the page on DEMO_DAY (else `wide.today`), each step inside the page
# (`window.arkShots`) or a hand's, light then dark.
#
#   app-web.sh <out> <site> <app>     (ARK_WEB_SHOTS: another shots.json, to take a few)
#
# Writes <out>/device.json and <out>/<theme>/<id>.png, each with its
# <id>.tree.txt (what a step can name). Run from the repository's root,
# where `node` can `require('playwright')` with its Chromium installed
# (`npx playwright install chromium` on a runner).
set -euo pipefail
out=$1
site=$2
app=$3
here=$(cd "$(dirname "$0")" && pwd)
[ -f "$site/index.html" ] || { echo "::error::no index.html in $site"; exit 1; }

# What it is drawn with, pinned so that every run draws the same: DejaVu,
# the desktop's shots' sans-serif (app-desktop.sh), as the only font for
# words fontconfig knows; the flake's nixpkgs' when nix is here, else the
# system's.
fonts=/usr/share/fonts/truetype/dejavu
if command -v nix > /dev/null; then
  pinned=$(nix build --no-link --print-out-paths --inputs-from . nixpkgs#dejavu_fonts 2> /dev/null) && fonts=$pinned/share/fonts
fi
[ -d "$fonts" ] || { echo "::error::no DejaVu at $fonts"; exit 1; }
# And Noto's colour emoji, the desktop's (app-desktop.sh): with DejaVu
# alone a category's emoji was drawn as a box. The system's where nix is
# not, and none where neither has one.
emoji=/usr/share/fonts/truetype/noto
if command -v nix > /dev/null; then
  pinned=$(nix build --no-link --print-out-paths --inputs-from . nixpkgs#noto-fonts-color-emoji 2> /dev/null) && emoji=$pinned/share/fonts
fi
emoji_dir=""
[ -d "$emoji" ] && emoji_dir="<dir>$emoji</dir>"
conf=$(mktemp -d)
cat > "$conf/fonts.conf" <<EOF
<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "fonts.dtd">
<fontconfig>
  <dir>$fonts</dir>
  $emoji_dir
  <cachedir>$conf/cache</cachedir>
  <!-- Every family the page names is DejaVu Sans: fontconfig answers any
       name with its nearest font, and a name it has never heard of
       (-apple-system) would otherwise come back as DejaVu Serif. -->
  <match target="pattern"><edit name="family" mode="prepend_first"><string>DejaVu Sans</string></edit></match>
</fontconfig>
EOF

# An app whose shots are of its demo (shots.json's `wide.web.demo`) is served
# as the site publishes it (nix/channel.py's `web … demo`): the page is the
# demo by where it is (`data-ark-demo`), with no `?demo` in its address.
shots_file=${ARK_WEB_SHOTS:-$PWD/$app/src/demo/shots.json}
if [ "$(jq -r '.wide.web.demo // false' "$shots_file")" = true ]; then
  served=$conf/site
  # The stable channel's page: the theme (its band's colours) is unread.
  python3 -I "$here/../../nix/channel.py" web "$site" "$served" / - stable demo
  site=$served
fi

# The page on a free port of the loopback, stopped however this ends.
port=$(python3 -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')
python3 -m http.server "$port" --bind 127.0.0.1 --directory "$site" > /dev/null 2>&1 &
server=$!
trap 'kill $server 2> /dev/null; rm -rf "$conf"' EXIT
for _ in $(seq 50); do
  curl -sf "http://127.0.0.1:$port/" > /dev/null && break
  sleep 0.1
done

mkdir -p "$out"
echo "$app web"
FONTCONFIG_FILE=$conf/fonts.conf timeout 900 node "$here/web-shots.js" "$shots_file" "http://127.0.0.1:$port" "$out"
