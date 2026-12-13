"""Build test-only timeout/unsupervised RAM limiter; never ship this helper."""
import os,subprocess
from pathlib import Path
HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]
zig=Path('E:/casino-99/analysis/trimui-toolchain/zig-x86_64-windows-0.15.2/zig.exe')
env=dict(os.environ,ZIG_LIB_DIR=str(zig.parent/'lib'),
    ZIG_GLOBAL_CACHE_DIR=str(ROOT/'work/guard-r7/zig-global'),ZIG_LOCAL_CACHE_DIR=str(ROOT/'work/guard-r7/zig-local'))
subprocess.run([zig,'cc','-target','aarch64-linux-gnu.2.33','-mcpu=cortex_a53','-O2','-Wall','-Wextra','-Werror',
    HERE/'src/game_fixture_run.c','-o',HERE/'game-fixture-run'],check=True,env=env)
print('TEST_ONLY_FIXTURE_RUN_BUILT')
