from pathlib import Path
import os,subprocess
r=Path(__file__).resolve().parents[1];e=os.environ.copy();e['ZIG_GLOBAL_CACHE_DIR']=str(r/'build/zig-global');e['ZIG_LOCAL_CACHE_DIR']=str(r/'build/zig-local')
subprocess.run(['E:/casino-99/analysis/trimui-toolchain/zig-x86_64-windows-0.15.2/zig.exe','cc','-target','aarch64-linux-gnu.2.33','-shared','-fPIC','-O2',str(r/'scripts/fixture_keys.c'),'-o',str(r/'build/fixture-keys.so')],env=e,check=True,timeout=60)
