#!/bin/bash
# Makes target/Fourth-Goal-Windows.zip on Linux. Needs mingw-w64, zip and Pillow for Python.
set -e; cd "$(dirname "$0")/.."; T=x86_64-pc-windows-gnu; W=x86_64-w64-mingw32; O=target/win; mkdir -p $O/icon
python3 -I -c 'import sys; from PIL import Image; Image.open(sys.argv[1]).convert("RGBA").save(sys.argv[2], sizes=[(16,16),(32,32),(48,48),(64,64),(128,128),(256,256)])' assets/icon.png $O/icon/icon.ico
echo '1 ICON "icon.ico"' > $O/icon/icon.rc; (cd $O/icon && $W-windres icon.rc -O coff -o icon.o)
export CC_x86_64_pc_windows_gnu=$W-gcc-posix CXX_x86_64_pc_windows_gnu=$W-g++-posix CXXSTDLIB_x86_64_pc_windows_gnu="static=stdc++" CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=$W-gcc-posix
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-C link-args=-static -L native=$(dirname "$($W-g++-posix -print-file-name=libstdc++.a)")"
cargo rustc --release --bin fourth-goal --target $T --target-dir $O -- -C link-arg="$PWD/$O/icon/icon.o"
# It has to open on a computer with nothing else installed.
! $W-objdump -p $O/$T/release/fourth-goal.exe | grep -iE "DLL Name: (libstdc|libgcc|libwinpthread)"
rm -rf target/zip; mkdir target/zip; cp $O/$T/release/fourth-goal.exe target/zip/Fourth-Goal.exe; cp CREDITS.md target/zip/Credits.txt
rm -f target/Fourth-Goal-Windows.zip; (cd target/zip && zip -9q ../Fourth-Goal-Windows.zip *)
