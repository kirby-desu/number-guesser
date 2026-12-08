#!/bin/bash

set -e

GAME_DIR="build/linux/game"
mkdir -p "$GAME_DIR/assets"

cargo build --release || {
    echo "Build failed!"
    exit 1
}

# Executable
cp -f "target/release/number-guesser" "$GAME_DIR" || exit 1
chmod -x "$GAME_DIR/number-guesser"

# Game Resources
cp -f "LICENSE" "$GAME_DIR/" || exit 1
cp -f "game_resources/assets/about.tff" "$GAME_DIR/assets/" || exit 1
cp -f "game_resources/assets/rules.tff" "$GAME_DIR/assets/" || exit 1


echo "Build successfully completed!"