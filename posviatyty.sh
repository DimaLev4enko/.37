#!/bin/sh
# Освячує код: гілка original (тут) -> master (сусідня тека format37-37). Далі там: перевірити, git commit, git push.
#   ./posviatyty.sh [ТЕКА]
set -e
cd "$(dirname "$0")"
cargo run --release -q -p bless -- . "${1:-../format37-37}"
