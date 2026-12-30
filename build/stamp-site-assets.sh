#!/usr/bin/env bash
set -euo pipefail

# Add `?v=<version>` to the site's own scripts, stylesheets, and data files, so browsers and the CDN
# load the new files right after each deploy instead of keeping cached copies for hours.
# Changes files in place: run it on a staged copy, never on site/ itself.
#
# Usage:
#   build/stamp-site-assets.sh <staged-site-dir> <version>

DIR="${1:?Usage: build/stamp-site-assets.sh <staged-site-dir> <version>}"
VERSION="${2:?Usage: build/stamp-site-assets.sh <staged-site-dir> <version>}"

if [[ ! "$VERSION" =~ ^[A-Za-z0-9._-]+$ ]]; then
    echo "ERROR: Invalid version '${VERSION}'" >&2
    exit 1
fi

sed -i -E "s#(<script src=|<link rel=\"stylesheet\" href=)\"(/?[A-Za-z0-9._-]+\.(js|css))\"#\1\"\2?v=${VERSION}\"#g" "$DIR"/*.html
# Files that the scripts load themselves
sed -i "s#docs-content-\${lang}\.js#&?v=${VERSION}#" "$DIR/docs.js"
sed -i "s#fetch(\"hardening-rules\.json#&?v=${VERSION}#" "$DIR/hardening-rules.js"

# Fail the deploy if a reference changed shape and was missed
if grep -nE '<(script|link)[^>]*(src|href)="[^":]+\.(js|css)"' "$DIR"/*.html; then
    echo "ERROR: The site files above were not stamped" >&2
    exit 1
fi
grep -Fq ".js?v=${VERSION}\`" "$DIR/docs.js"
grep -Fq ".json?v=${VERSION}\"" "$DIR/hardening-rules.js"
