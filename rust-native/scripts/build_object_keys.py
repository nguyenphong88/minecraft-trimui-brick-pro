from pathlib import Path
import os,subprocess
r=Path(__file__).resolve().parents[1];env=os.environ.copy();env['ZIG_GLOBAL_CACHE_DIR']=str(r/'build/zig-global');env['ZIG_LOCAL_CACHE_DIR']=str(r/'build/zig-local');env['TEMP']=str(r/'build');env['TMP']=str(r/'build')
subprocess.run(['E:/casino-99/analysis/trimui-toolchain/zig-x86_64-windows-0.15.2/zig.exe','cc','-target','aarch64-linux-gnu.2.33','-shared','-fPIC','-O2',str(r/'scripts/object_keys.c'),'-ldl','-o',str(r/'build/object_keys.so')],env=env,check=True,timeout=60)
