#!/usr/bin/env bash
# Builds one tool for this runner's system into out/<tool>-<os>/ (bin/ + licenses/).
#   bash .github/scripts/build.sh <pdfcraft|wordcraft|deckcraft|imgv|localm> <macos|linux>
# macOS: aarch64 + x86_64 built on one Apple-silicon runner (macos-latest) and joined into a universal binary.
set -euo pipefail

tool=$1
os=$2
root=$PWD
out=$root/out/$tool-$os
rm -rf "$out"
mkdir -p "$out/bin" "$out/licenses"

licences() { # copy the licence files that exist in folder $1 into licenses/$2
  local from=$root/$1 to=$out/licenses/$2 f
  mkdir -p "$to"
  for f in LICENSE LICENSE-MIT LICENSE-APACHE NOTICE ATTRIBUTION.md; do
    if [ -f "$from/$f" ]; then cp "$from/$f" "$to/"; fi
  done
  if [ -d "$from/licenses" ]; then cp -R "$from/licenses" "$to/"; fi
}

cargo_tool() { # folder, binary, cargo package arguments
  local dir=$1 bin=$2 pkg=$3
  cd "$root/$dir"
  if [ "$os" = macos ]; then
    # shellcheck disable=SC2086
    cargo build --release --locked $pkg --target aarch64-apple-darwin --target x86_64-apple-darwin
    lipo -create -output "$out/bin/$bin" \
      "target/aarch64-apple-darwin/release/$bin" "target/x86_64-apple-darwin/release/$bin"
  else
    # shellcheck disable=SC2086
    cargo build --release --locked $pkg
    cp "target/release/$bin" "$out/bin/$bin"
  fi
  cd "$root"
  licences "$dir" "$tool"
}

localm() {
  local src=$root/LocaLM/llama.cpp
  local opts="-DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DGGML_NATIVE=OFF -DGGML_OPENMP=OFF
    -DLLAMA_CURL=OFF -DLLAMA_OPENSSL=OFF -DLLAMA_BUILD_TESTS=OFF -DLLAMA_BUILD_EXAMPLES=OFF -DLLAMA_BUILD_SERVER=OFF"
  local arch
  if [ "$os" = macos ]; then
    # Metal and its shader library are built in; ggml picks the CPU code by CMAKE_OSX_ARCHITECTURES.
    for arch in arm64 x86_64; do
      # shellcheck disable=SC2086
      cmake -S "$src" -B "$root/build-localm-$arch" $opts -DCMAKE_OSX_ARCHITECTURES=$arch
      cmake --build "$root/build-localm-$arch" --config Release --target llama-mtmd-cli -j 4
    done
    lipo -create -output "$out/bin/localm" \
      "$root/build-localm-arm64/bin/llama-mtmd-cli" "$root/build-localm-x86_64/bin/llama-mtmd-cli"
  else
    # shellcheck disable=SC2086
    cmake -S "$src" -B "$root/build-localm" $opts
    cmake --build "$root/build-localm" --config Release --target llama-mtmd-cli -j "$(nproc)"
    cp "$root/build-localm/bin/llama-mtmd-cli" "$out/bin/localm"
  fi
  licences LocaLM localm
  mkdir -p "$out/licenses/localm/llama.cpp"
  cp "$src/LICENSE" "$out/licenses/localm/llama.cpp/"
  cp -R "$src/licenses" "$out/licenses/localm/llama.cpp/"
}

case $tool in
  pdfcraft | wordcraft | deckcraft) cargo_tool "$tool" "$tool-cli" "-p $tool-cli" ;;
  imgv) cargo_tool IMGV imgv "" ;;
  localm) localm ;;
  *) echo "unknown tool: $tool" >&2; exit 2 ;;
esac

chmod +x "$out"/bin/*
for b in "$out"/bin/*; do
  file "$b"
  if [ "$os" = macos ]; then lipo -info "$b"; else ldd "$b" || true; fi
done
tar -C "$root/out" -czf "$root/out/$tool-$os.tar.gz" "$tool-$os"
