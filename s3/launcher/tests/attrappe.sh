#!/usr/bin/env bash
# Ersatz für s3-starten.sh und s3play in Tests. ATTRAPPE_* steuert das Verhalten.
for a in "$@"; do
    if [ "$a" = list ]; then
        printf '%s\n' "${ATTRAPPE_MONITORE:-display 0: Testmonitor              2560x1440 at 0+0 (primary)}"
        exit 0
    fi
done
[ -n "${ATTRAPPE_ZIEL:-}" ] && { printf '%s\n' "$@" > "$ATTRAPPE_ZIEL"; ATTRAPPE_SELBST="$0" env > "$ATTRAPPE_ZIEL.env"; }
echo "display: Testmonitor"
[ -n "${ATTRAPPE_MELDUNG:-}" ] && echo "$ATTRAPPE_MELDUNG" >&2
sleep "${ATTRAPPE_DAUER:-0}"
[ -n "${ATTRAPPE_SIGNAL:-}" ] && kill -"$ATTRAPPE_SIGNAL" $$
[ -n "${ATTRAPPE_FERTIG:-}" ] && touch "$ATTRAPPE_FERTIG"
exit "${ATTRAPPE_CODE:-0}"
