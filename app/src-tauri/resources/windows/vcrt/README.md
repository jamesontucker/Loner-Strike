# Microsoft Visual C++ runtime for llama-server (Windows, x64)

`msvcp140.dll`, `vcruntime140.dll` and `vcruntime140_1.dll`, version 14.44.35211.0, copied unchanged from
Visual Studio 2022's redistributable folder (`VC\Redist\MSVC\14.44.35112\x64\Microsoft.VC143.CRT`).

The app builds them in (`smartchat/runtime.rs`, `VCRT`) and writes them next to the llama-server it
downloads from llama.cpp's GitHub releases. Those builds link the Visual C++ runtime as DLLs; without a
copy beside them Windows loads the one in System32, and one older than 14.40 (Steam's installers left
14.28 from 2020 on many PCs) crashes llama-server as it starts: 0xC0000005 in msvcp140.dll (MSVC 17.10's
constexpr `std::mutex`). A program's own folder is searched before System32, so these are used instead.

These files are Microsoft's "Redistributable Code" (Visual Studio 2022 license terms and its
redist.txt): an application may ship them in its own folder ("app-local").

| file | bytes | sha256 |
|---|---|---|
| msvcp140.dll | 557728 | 0f885b509a685d2bbfa652fed26b5fb31d88fbdab0a978c641d1c7b8aa460aa9 |
| vcruntime140.dll | 124544 | d5e4d9a3e835fa679450145d6a7d94e36573a509317111904d9b3712c30d9066 |
| vcruntime140_1.dll | 49792 | 1f2d41c4aa5db0bc33ebf7b66d72943a817d7ce6cbe880502a9403823633093f |

They aren't listed in the bundle's resources: the app carries them in its own exe.
