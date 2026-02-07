set shell := ["bash", "-euo", "pipefail", "-c"]

default:
  @just --list

rust-build:
  cd rust && cargo build -p ghostty-vt

rust-test:
  cd rust && cargo test -p ghostty-vt

rust-vt-parity:
  ./test/rust-vt-parity.sh
