@echo off
set ZIG_GLOBAL_CACHE_DIR=E:\casino-99\minecraft-trimui-brick-pro\rust-native\build\zig-global
set ZIG_LOCAL_CACHE_DIR=E:\casino-99\minecraft-trimui-brick-pro\rust-native\build\zig-local
"E:\casino-99\analysis\trimui-toolchain\zig-x86_64-windows-0.15.2\zig.exe" cc -target aarch64-linux-gnu.2.33 -mcpu=cortex_a53 %*
