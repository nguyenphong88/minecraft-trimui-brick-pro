from pathlib import Path
import os,subprocess,sys,json
R=Path(__file__).resolve().parents[1];env=os.environ.copy();env['ZIG_GLOBAL_CACHE_DIR']=str(R/'build/zig-global');env['ZIG_LOCAL_CACHE_DIR']=str(R/'build/zig-local')
p=subprocess.run(['E:/casino-99/analysis/trimui-toolchain/zig-x86_64-windows-0.15.2/zig.exe','cc','-target','aarch64-linux-gnu.2.33','-mcpu=cortex_a53','-O2','-Wall','-Wextra','-Werror',str(R/'src/supervisor.c'),'-o',str(R/'build/brickrust-supervisor')],env=env,capture_output=True,text=True,timeout=90);print(p.stdout+p.stderr);assert p.returncode==0
from elf_abi import inspect
abi=inspect(R/'build/brickrust-supervisor');assert abi['max_glibc']<=(2,33);(R/'reports/supervisor-build.json').write_text(json.dumps(abi,indent=2));print('SUPERVISOR_ARM64_BUILD_PASS')
