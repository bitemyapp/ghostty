#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." &> /dev/null && pwd)"

examples=(
  c-vt
  c-vt-sgr
  c-vt-paste
  c-vt-key-encode
)

tmpdir="$(mktemp -d)"
cleanup() {
  rm -rf "${tmpdir}"
}
trap cleanup EXIT

echo "Running Rust vs Zig VT parity checks..."

for ex in "${examples[@]}"; do
  ex_dir="${ROOT_DIR}/example/${ex}"
  zig_out="${tmpdir}/${ex}.zig.out"
  rust_out="${tmpdir}/${ex}.rust.out"
  diff_out="${tmpdir}/${ex}.diff"

  echo "== ${ex} =="
  (
    cd "${ex_dir}"
    zig build run > "${zig_out}"
    zig build run -Duse-rust-vt=true > "${rust_out}"
  )

  if diff -u "${zig_out}" "${rust_out}" > "${diff_out}"; then
    echo "PARITY: OK"
  else
    echo "PARITY: DIFF"
    cat "${diff_out}"
    exit 1
  fi
done

echo "All Rust VT parity checks passed."
