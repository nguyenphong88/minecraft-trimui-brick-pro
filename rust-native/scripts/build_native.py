from pathlib import Path
import shutil,subprocess,json,hashlib,os,sys
r=Path('E:/casino-99/minecraft-trimui-brick-pro/rust-native');b=r/'build';lib=b/'link-libs';lib.mkdir(exist_ok=True)
sdl=Path('E:/casino-99/analysis/tg4040-stock/rootfs/usr/trimui/lib/libSDL2-2.0.so.0.3000.8');shutil.copyfile(sdl,lib/'libSDL2.so')
env_probe=os.environ.copy();env_probe['TEMP']=str(b);env_probe['TMP']=str(b);env_probe['ZIG_GLOBAL_CACHE_DIR']=str(b/'zig-link-global');env_probe['ZIG_LOCAL_CACHE_DIR']=str(b/'zig-link-local')
(b/'link-probe.c').write_text('int main(void){return 0;}\n')
subprocess.run(['E:/casino-99/analysis/trimui-toolchain/zig-x86_64-windows-0.15.2/zig.exe','cc','-target','aarch64-linux-gnu.2.33','-mcpu=cortex_a53','-pie',str(b/'link-probe.c'),'-o',str(b/'link-probe')],env=env_probe,check=True,timeout=120)
cache=b/'zig-link-global/o'
def unique(name):
 found=list(cache.rglob(name));assert len(found)==1,(name,found);return found[0]
for soname in ['libc.so.6','libm.so.6','libpthread.so.0','libdl.so.2','librt.so.1','libutil.so.1']:
 source=unique(soname);shutil.copyfile(source,lib/(soname.split('.so')[0]+'.so'))
gcc=Path('E:/casino-99/analysis/minecraft-legacy-visualization/tg4040-work/stock-ref/lib/libgcc_s.so.1');shutil.copyfile(gcc,lib/'libgcc_s.so')
crt=unique('Scrt1.o')
nonshared=unique('libc_nonshared.a')
lld=r/'tools/toolchain/lib/rustlib/x86_64-pc-windows-msvc/bin/rust-lld.exe'
cmd=[str(r/'tools/toolchain/bin/rustc.exe'),'--edition=2021','--crate-name','brickrust','--print','link-args',str(r/'src/main.rs'),'--target','aarch64-unknown-linux-gnu','-C','opt-level=2','-C','panic=abort','-C','target-cpu=cortex-a53','-C','linker='+str(lld),'-C','linker-flavor=ld.lld','-C','link-arg=--fix-cortex-a53-843419','-C','link-arg='+str(crt),'-C','link-arg='+str(nonshared),'-C','link-arg=--dynamic-linker=/lib/ld-linux-aarch64.so.1','-C','link-arg=-rpath=/usr/trimui/lib','-C','link-arg=-z','-C','link-arg=text','-L','native='+str(lib),'-o',str(b/'brickrust')]

env=os.environ.copy();env['TMP']=str(b);env['TEMP']=str(b);env['CARGO_HOME']=str(r/'tools/cargo-home');env['CARGO_TARGET_DIR']=str(b/'cargo-target')
p=subprocess.run(cmd,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=180);log=p.stdout.decode(errors='replace');(r/'reports/build.log').write_text(log,encoding='utf-8');print(log[-6500:]);print('RUST_ARM64_BUILD_EXIT',p.returncode)
if p.returncode:raise SystemExit(p.returncode)
assert '--fix-cortex-a53-843419' in log,'Required CPU erratum flag missing from actual linker invocation'
assert '-z text' in log or '"text"' in log,'Text relocation rejection flag missing'
from elf_abi import inspect
abi=inspect(b/'brickrust');assert abi['max_glibc']<=(2,33);assert abi['interpreter']=='/lib/ld-linux-aarch64.so.1'
proof={'command':cmd,'rustc':subprocess.check_output([cmd[0],'--version']).decode().strip(),'elf_sha256':hashlib.file_digest((b/'brickrust').open('rb'),'sha256').hexdigest(),'elf_bytes':(b/'brickrust').stat().st_size,'abi':abi,'stock_sdl2_source':str(sdl),'stock_sdl2_sha256':hashlib.file_digest(sdl.open('rb'),'sha256').hexdigest(),'runtime':'NOT TESTED','physical_TG4040':'NOT TESTED'};(r/'reports/build.json').write_text(json.dumps(proof,indent=2));print(json.dumps(proof,indent=2)[-2200:])
