#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

source_dir=build/rustSolveIt
upstream=https://github.com/once-ere/rustSolveIt_macos-silicon_SUNDIALS_7_8_0.git
revision=f656982a9eed262f5d99a7dba1753f3f19171f87
if [ ! -e "$source_dir" ]; then
  git init -q "$source_dir"
  git -C "$source_dir" fetch -q --depth=1 "$upstream" "$revision"
  git -C "$source_dir" checkout -q --detach FETCH_HEAD
fi
if [ ! -e "$source_dir/.git" ] ||
   [ "$(git -C "$source_dir" rev-parse HEAD)" != "$revision" ] ||
   [ -n "$(git -C "$source_dir" status --porcelain --untracked-files=no -- sundials_rs)" ]; then
  printf 'Expected a clean SUNDIALS checkout at %s in %s; existing files were left in place.\n' \
    "$revision" "$source_dir" >&2
  exit 1
fi

export CARGO_TARGET_DIR="$PWD/build/sol-sundials-target"
cargo build --release --offline --locked --manifest-path sol/sundials_solver/Cargo.toml
mkdir -p build/sol-bin
cp "$CARGO_TARGET_DIR/release/sundials_solver" build/sol-bin/sundials_solver
