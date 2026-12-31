#!/usr/bin/env bash
# Refresh this file when updating Cargo.lock. Requires cargo-about 0.9.3.
set -euo pipefail
cd "$(dirname "$0")/.."
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
cargo-about generate --locked --fail scripts/licenses.hbs -o "$tmp/raw"
sed -e 's/[[:space:]]*$//' "$tmp/raw" | awk 'NF{z=0}{if(NF==0)z++;if(z<=1)print}' | sed '${/^[[:space:]]*$/d;}' > "$tmp/notices"

# cargo-about can fall back to a blank MIT template. Keep the original
# copyright texts for those exact package versions in the companion file.
test -s licenses/SUPPLEMENTAL-NOTICES.txt
awk '
    NR == FNR { covered[$0] = 1; next }
    /^=====+$/ { n = 0 }
    /^  [a-zA-Z0-9_-]+ [0-9]/ { packages[++n] = $0 }
    /^See SUPPLEMENTAL-NOTICES.txt / {
        for (i = 1; i <= n; i++) {
            if (!(packages[i] in covered)) {
                print "Missing supplemental MIT notice for " substr(packages[i], 3) > "/dev/stderr"
                missing = 1
            }
        }
    }
    END { exit missing }
' licenses/SUPPLEMENTAL-NOTICES.txt "$tmp/notices"
cp "$tmp/notices" licenses/THIRD_PARTY.txt
