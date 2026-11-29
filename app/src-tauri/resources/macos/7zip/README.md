# 7-Zip for Mac

`7zz` is the official 7-Zip 26.05 console build for macOS (universal: Apple silicon and Intel),
from [ip7z/7zip](https://github.com/ip7z/7zip/releases/tag/26.05) (`7z2605-mac.tar.xz`, the
download 7-zip.org links to; sha256
`12ef6830317743cfd3f0ab1724bde43fcc270d8b6d8564f8c12c2a2b7f993570`), unmodified.
The Mac's bsdtar lists but can't unpack RAR files that use filters ("Parsing filters is
unsupported"), which many older maps do, so archive.rs unpacks those with it, as the Windows
and Linux builds do with their bundled 7-Zip.

sha256 of `7zz`: `8e495531e1b2b8cb169ca583493922d4ab386007756418c15b95f07f642c35fb`

It isn't a bundle resource: a program in the app's Resources folder isn't code-signed, and
notarization refuses an unsigned one. The release build (.github/workflows/release.yml) checks
it against the sha256 above and hands it to Tauri as an external binary
(`binaries/7zz-universal-apple-darwin`), which puts it next to the app's own program
(Contents/MacOS/7zz) and signs it with the app's identity and the hardened runtime. This
License.txt and README.md go in as resources (tauri.macos.conf.json).

7-Zip is under the GNU LGPL, with the unRAR restriction for its RAR code (License.txt).
