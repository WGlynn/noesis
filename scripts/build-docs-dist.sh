#!/usr/bin/env bash
# Rebuild docs/dist/ (html, txt, pdf) from the plain-language docs in docs/.
# Run it after editing any of them: the copies went stale once and kept claims the sources had already corrected.
# Needs pandoc and Chrome (set CHROME if it is not found).
#
#   scripts/build-docs-dist.sh
set -euo pipefail
cd "$(dirname "$0")/.."

DOCS="WHAT-IS-NOESIS NOESIS-ONEPAGER NOESIS-FOR-DUMMIES NOESIS-FAQ NOESIS-LITEPAPER"
OUT=docs/dist
for c in "${CHROME:-}" "$(command -v google-chrome || true)" "$(command -v chromium || true)" \
  "/c/Program Files/Google/Chrome/Application/chrome.exe" \
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"; do
  [ -n "$c" ] && [ -x "$c" ] && { CHROME="$c"; break; }
done
[ -x "${CHROME:-}" ] || { echo "Chrome not found; set CHROME" >&2; exit 3; }

TMP=$OUT/.build && mkdir -p "$TMP" && trap 'rm -rf "$TMP"' EXIT

# Links between docs point at GitHub (a relative link in a PDF becomes a path on the machine that printed it).
# Mermaid diagrams would print as source code, so the copies leave them out.
cat > "$TMP/copy.lua" <<'LUA'
local base = "https://github.com/WGlynn/noesis/blob/master/docs/"
function Link(l)
  if not l.target:match("^%a+:") and not l.target:match("^#") then l.target = base .. l.target end
  return l
end
function CodeBlock(b) if b.classes:includes("mermaid") then return {} end end
LUA
cat > "$TMP/style.html" <<'CSS'
<style>
@page { size: letter; margin: 0.7in 0.8in; }
body { font: 10.5pt/1.45 -apple-system, "Segoe UI", Helvetica, Arial, sans-serif; color: #1a1a1a; max-width: 6.9in; margin: 0 auto; padding: 0; }
@media screen { body { padding: 2em 1.2em; } }
h1 { font-size: 17pt; margin: 0 0 .6em; } h2 { font-size: 12pt; margin: 1.3em 0 .4em; } h3 { font-size: 11pt; margin: 1em 0 .3em; }
p { margin: 0 0 .6em; } ul, ol { margin: .3em 0 .7em; padding-left: 1.3em; } li { margin-bottom: .25em; }
blockquote { margin: .6em 0; padding-left: .9em; border-left: 3px solid #ccc; }
hr { border: 0; border-top: 1px solid #ccc; margin: 1.2em 0; } a { color: #0b57d0; }
</style>
CSS

for d in $DOCS; do
  src=docs/$d.md
  title=$(sed -n 's/^# //p' "$src" | head -1)
  pandoc -f gfm "$src" --lua-filter "$TMP/copy.lua" -t plain --eol=lf -o "$OUT/$d.txt"
  # The template is ours, so pandoc's default page styles do not add a second set of margins.
  { printf '<!DOCTYPE html>\n<html lang="en">\n<head>\n<meta charset="utf-8">\n<meta name="viewport" content="width=device-width, initial-scale=1">\n<title>%s</title>\n' "$title"
    cat "$TMP/style.html"; printf '</head>\n<body>\n'
    pandoc -f gfm "$src" --lua-filter "$TMP/copy.lua" -t html --eol=lf
    printf '</body>\n</html>\n'; } > "$OUT/$d.html"
  abs=$(cd "$OUT" && { pwd -W 2>/dev/null || pwd; })
  "$CHROME" --headless --disable-gpu --no-pdf-header-footer "--print-to-pdf=$abs/$d.pdf" "file:///${abs#/}/$d.html" 2>&1 | grep -E "ERROR:.*print" >&2 || true
  [ "$OUT/$d.pdf" -nt "$OUT/$d.html" ] || { echo "$d.pdf was not written" >&2; exit 4; }
  if grep -aqE 'file:///' "$OUT/$d.pdf"; then echo "$d.pdf contains a local file link" >&2; exit 5; fi
  echo "built $d"
done
