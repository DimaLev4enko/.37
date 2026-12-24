#!/bin/sh
# Збирає пакет для NixOS тут, на ПК (контейнер nixos/nix), і ставить готове на ноут.
#   ff37/to-nix.sh користувач@ноут
set -e
cd "$(dirname "$0")/.."
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
mkdir "$T/src" "$T/out"
git archive HEAD | tar x -C "$T/src"
docker run --rm -v nix37:/nix -v "$T/src:/src:ro" -v "$T/out:/out" nixos/nix:latest sh -c '
  export NIX_CONFIG="experimental-features = nix-command flakes
cores = 8
max-jobs = 1"
  o=$(nix build path:/src --no-link --print-out-paths) && nix-store --export "$o" > /out/pkg && echo "$o" > /out/path'
P=$(cat "$T/out/path")
# Решта залежностей - ті самі, що вже стоять на ноуті; чого бракує, візьме з кешу nixpkgs.
ssh "$1" 'nix-store --import' < "$T/out/pkg"
ssh "$1" "nix profile remove format37 ffmpeg37 ff37 2>/dev/null; nix profile add '$P'"
echo "На ноуті: $P"
