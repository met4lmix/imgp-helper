# Builds

macOS and Linux builds of a few open-source command-line tools.

## Contents

| Folder | Builds | Based on | Licence |
|---|---|---|---|
| `pdfcraft/` | `pdfcraft-cli` | [storytold/pdfcraft](https://github.com/storytold/pdfcraft) v0.18.2, with changes | MIT OR Apache-2.0 |
| `wordcraft/` | `wordcraft-cli` | [storytold/wordcraft](https://github.com/storytold/wordcraft) v0.20.2, with one fix | MIT OR Apache-2.0 |
| `deckcraft/` | `deckcraft-cli` | [storytold/deckcraft](https://github.com/storytold/deckcraft) v0.20.0 | MIT OR Apache-2.0 |
| `LocaLM/` | `llama-mtmd-cli` | [llama.cpp](https://github.com/ggml-org/llama.cpp) b11913 with the [Unlimited-OCR-2 patch](https://huggingface.co/RX5950XT/Unlimited-OCR-2-GGUF) | AGPL-3.0-only (llama.cpp and the patch: MIT, see `LocaLM/NOTICE`) |
| `IMGV/` | `imgv` | original | AGPL-3.0-only |

Upstream versions are listed in each folder's `UPSTREAM` file or README. Upstream trademarks have been removed from the forked projects, and their `NOTICE` files say so.

## Platforms

| Platform | Targets |
|---|---|
| macOS | `aarch64-apple-darwin` and `x86_64-apple-darwin`, combined with `lipo` |
| Linux | `x86_64-unknown-linux-gnu` |

## Building

```bash
cd pdfcraft  && cargo build --release --locked -p pdfcraft-cli
cd wordcraft && cargo build --release --locked -p wordcraft-cli
cd deckcraft && cargo build --release --locked -p deckcraft-cli
cd IMGV      && cargo build --release --locked
```

```bash
cd LocaLM/llama.cpp
cmake -B build -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DGGML_NATIVE=OFF \
  -DLLAMA_CURL=OFF -DLLAMA_OPENSSL=OFF -DLLAMA_BUILD_TESTS=OFF -DLLAMA_BUILD_EXAMPLES=OFF -DLLAMA_BUILD_SERVER=OFF
cmake --build build --config Release --target llama-mtmd-cli -j
```

## Licences

Each folder keeps its own `LICENSE*`, `NOTICE`, `ATTRIBUTION.md` and `licenses/` files. `IMGV/` and `LocaLM/` are
under the GNU Affero General Public License v3: anyone who passes on a copy, changed or not, or runs a changed copy
as a network service, must publish its full source under the same licence. Bundled fonts and other assets keep the licences listed there.
