# GCC's OpenMP runtime for llama-server (Linux, x86_64)

`libgomp.so.1` (the file `usr/lib/x86_64-linux-gnu/libgomp.so.1.0.0`, unchanged) from Ubuntu 22.04's
package `libgomp1` 12.3.0-1ubuntu1~22.04.5 (source package `gcc-12`), downloaded from
`https://archive.ubuntu.com/ubuntu/pool/main/g/gcc-12/libgomp1_12.3.0-1ubuntu1~22.04.5_amd64.deb`
(sha256 `8527ebbdda9ebc63102676f8de0c7de2ec02e9fec96f8f850919826718f412fa`, as listed in jammy-updates'
`main/binary-amd64/Packages.gz`, whose sha256 is in that suite's signed InRelease).

The app builds it in (`smartchat/runtime.rs`, `LIBGOMP`) and writes it next to the llama-server it
downloads from llama.cpp's GitHub releases (`llama-b12858-bin-ubuntu-x64.tar.gz` and its Vulkan build).
Those builds link OpenMP from the system and don't carry it: on a desktop without GCC's runtime package
llama-server can't start ("error while loading shared libraries: libgomp.so.1"). Every library in the
archive has RUNPATH `$ORIGIN`, so this copy beside them is found first. It needs only the C library
(up to GLIBC_2.34), which every system the app runs on has.

It's built into the app's own program rather than listed in the bundle's resources, so the AppImage's
packager (linuxdeploy) can't rewrite it, and the .deb and .rpm carry it too.

License: GNU GPL version 3 with the GCC Runtime Library Exception 3.1 (Ubuntu's
`/usr/share/doc/gcc-12-base/copyright`). Its source is Ubuntu's `gcc-12` 12.3.0-1ubuntu1~22.04.5 source
package (`apt-get source gcc-12`, or https://launchpad.net/ubuntu/+source/gcc-12).

| file | bytes | sha256 |
|---|---|---|
| libgomp.so.1 | 298776 | 544381767564b4b770c51855c0b1cb39ad46e3ff41f8c2e92978c42e3a7b4fa6 |
