@echo off
rem LocaLM: builds the patched llama.cpp's llama-mtmd-cli into LocaLM\build\bin\llama-mtmd-cli.exe (one static exe).
rem Usage: build.cmd <vcvars64.bat> <cmake.exe> [extra cmake options]
rem CPU build for any x64 CPU since Haswell (AVX2 / FMA / F16C). For an NVIDIA GPU add -DGGML_CUDA=ON (needs the
rem CUDA Toolkit); then run it with -ngl 99 to put the layers on the GPU.
setlocal
set "PATH=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer;%PATH%"
call %1 >nul || exit /b 1
set "NINJA_DIR=%VSINSTALLDIR%Common7\IDE\CommonExtensions\Microsoft\CMake\Ninja"
if exist "%NINJA_DIR%\ninja.exe" set "PATH=%NINJA_DIR%;%PATH%"
rem cd first: shift also moves %0
cd /d "%~dp0"
set "CMAKE=%~2"
shift
shift
"%CMAKE%" -S llama.cpp -B build -G Ninja -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF ^
  -DLLAMA_CURL=OFF -DLLAMA_OPENSSL=OFF -DLLAMA_BUILD_TESTS=OFF -DLLAMA_BUILD_EXAMPLES=OFF -DLLAMA_BUILD_SERVER=OFF ^
  -DGGML_NATIVE=OFF -DGGML_AVX2=ON -DGGML_FMA=ON -DGGML_F16C=ON -DGGML_BMI2=ON -DGGML_OPENMP=OFF %1 %2 %3 %4 || exit /b 1
"%CMAKE%" --build build --config Release --target llama-mtmd-cli
