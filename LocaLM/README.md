# LocaLM

llama.cpp, patched to run **Unlimited-OCR-2** (Baidu, MIT) locally.

- `llama.cpp/`: llama.cpp **b11913** (commit 7aca0d2) with `patches/unlimited-ocr2.patch` applied (see `UPSTREAM`).
  The patch adds Unlimited-OCR-2's page-2D RoPE and DASH routed attention; without them the model's output is wrong.
  Only what the build needs is kept (no models, docs, tests, Python).
- `build.cmd`: Windows build of `llama-mtmd-cli` as one static exe.

The model files are not here. Get them from
[RX5950XT/Unlimited-OCR-2-GGUF](https://huggingface.co/RX5950XT/Unlimited-OCR-2-GGUF): a weights file such as
`Unlimited-OCR-2-Q4_K_M.gguf` and `mmproj-Unlimited-OCR-2-F16.gguf`.

## Building

```bash
cd llama.cpp
cmake -B build -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DGGML_NATIVE=OFF \
  -DLLAMA_CURL=OFF -DLLAMA_OPENSSL=OFF -DLLAMA_BUILD_TESTS=OFF -DLLAMA_BUILD_EXAMPLES=OFF -DLLAMA_BUILD_SERVER=OFF
cmake --build build --config Release --target llama-mtmd-cli -j
```

Add `-DGGML_CUDA=ON` for an NVIDIA GPU, then run with `-ngl 99`.

## Updating llama.cpp

Clone ggml-org/llama.cpp at the new tag, run `git apply --check patches/unlimited-ocr2.patch` (the patch author may
publish a newer one), apply it, copy the tree here without the folders listed in `UPSTREAM`, rebuild, and try a page.
