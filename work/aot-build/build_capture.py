"""Build test-only SDL capture/input hook; never ship with the SD app."""
from pathlib import Path
import os,subprocess
HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]
REFERENCE=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work')
zig=Path('E:/casino-99/analysis/trimui-toolchain/zig-x86_64-windows-0.15.2/zig.exe')
env=dict(os.environ,ZIG_LIB_DIR=str(zig.parent/'lib'),ZIG_GLOBAL_CACHE_DIR=str(ROOT/'work/guard-r7/zig-global'),ZIG_LOCAL_CACHE_DIR=str(ROOT/'work/guard-r7/zig-local'))
subprocess.run([zig,'cc','-target','aarch64-linux-gnu.2.33','-mcpu=cortex_a53','-shared','-fPIC','-O2','-Wall','-Wextra','-Werror',
    '-I',REFERENCE/'fixture-include','-I','E:/casino-99/analysis/scratch/sdl2308-arm64-software/SDL2-2.30.8/include',
    HERE/'src/capture_fixture.c',REFERENCE/'libSDL2-2.0.so.0','-ldl','-o',HERE/'capture-fixture.so'],env=env,check=True)
subprocess.run([zig,'cc','-target','aarch64-linux-gnu.2.33','-mcpu=cortex_a53','-O2','-Wall','-Wextra','-Werror',
    '-I',REFERENCE/'fixture-include','-I','E:/casino-99/analysis/scratch/sdl2308-arm64-software/SDL2-2.30.8/include',
    HERE/'src/capture_input_contract.c',REFERENCE/'libSDL2-2.0.so.0','-ldl','-o',HERE/'capture-input-contract'],env=env,check=True)
print('TEST_ONLY_CAPTURE_INPUT_HOOK_BUILT')
