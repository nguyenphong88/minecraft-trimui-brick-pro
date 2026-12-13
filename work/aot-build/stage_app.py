"""Prepare launcher text/helpers. Full package creation is gated on real game tests."""
from pathlib import Path
import json,re,zipfile

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]
DEST=HERE/'app-template'


def main():
    DEST.mkdir(exist_ok=True)
    session=(ROOT/'work/guard-r7/session.sh').read_text()
    session=session.replace('LaunchRevision=supervised-r7','LaunchRevision=aot-r27-test')
    session=session.replace('export ALSOFT_DRIVERS=alsa','export ALSOFT_DRIVERS=alsa\nexport MALLOC_ARENA_MAX=2')
    session=session.replace('mkdir -p "$RAM_HOME" || exit 73',
        'mkdir -p "$RAM_HOME" "$RAM_HOME/tmp" "$APP/data/tmp" || exit 73')
    session=session.replace('-Djava.awt.headless=true -Duser.home="$RAM_HOME"',
        '-Djava.awt.headless=true -Duser.home="$RAM_HOME" -Djava.io.tmpdir="$RAM_HOME/tmp"')
    session=session.replace('# HotSpot owns SIGSEGV for implicit null checks and safepoints.',
        '# Preserve launcher HotSpot and native runtime signal handlers.')
    session=session.replace('export BRICK_EXEC_LIB="$APP/bin/libmc-exec.so"',
        'export BRICK_EXEC_LIB="$APP/bin/libmc-exec.so"\n'
        'export BRICK_APP_ROOT="$APP" BRICK_EXEC_NATIVE="$APP/bin/minecraft-native"\n'
        'BRICK_NATIVE_SHA256=$(cat "$APP/native-target.sha256") || exit 66\n'
        'export BRICK_NATIVE_SHA256')
    session=session.replace('"$JAVA8" "$JAVA25" "$APP/bin/brick-auth"; do',
        '"$JAVA8" "$JAVA25" "$APP/bin/brick-auth" "$APP/bin/minecraft-native"; do')
    session=session.replace('printf \'Game=1.16.5\\nHeap=288MiB',
        'printf \'NativeClient=AOT-ELF-ARM64\\nGame=1.16.5\\nHeap=288MiB')
    session=session.replace('Heap=288MiB','Heap=192MiB').replace('-Xms48m -Xmx288m','-Xms32m -Xmx192m')
    session=session.replace('Heap=192MiB\\n','Heap=192MiB Young=16MiB AllocatorArenas=2 NettyArenas=1 NettyChunkConfigured=1MiB\\n')
    migration=r'''if [ ! -f "$INSTANCE/.performance-aot-test01" ]; then
    if [ ! -e "$INSTANCE/options.before-aot-test01.txt" ]; then
        cp "$INSTANCE/options.txt" "$INSTANCE/options.before-aot-test01.txt" || exit 73
    fi
    awk -F: '
        FNR==NR {
            if ($1 ~ /^(renderDistance|entityDistanceScaling|graphicsMode|ao|particles|biomeBlendRadius|mipmapLevels|maxFps|enableVsync|renderClouds)$/) wanted[$1]=$0
            next
        }
        { if ($1 in wanted) { print wanted[$1]; seen[$1]=1 } else print }
        END { for (key in wanted) if (!(key in seen)) print wanted[key] }
    ' "$APP/options.default.txt" "$INSTANCE/options.txt" > "$INSTANCE/options.aot-pending" || exit 73
    mv "$INSTANCE/options.aot-pending" "$INSTANCE/options.txt" || exit 73
    : > "$INSTANCE/.performance-aot-test01" || exit 73
fi
'''
    session,count=re.subn(r'if \[ ! -f "\$INSTANCE/\.performance-r5" \]; then.*?\nfi\n(?=VMS=)',lambda _:migration,session,count=1,flags=re.S)
    assert count==1,'Expected legacy performance migration not found'
    assert 'BRICK_EXEC_NATIVE="$APP/bin/minecraft-native"' in session
    assert '| awk' not in session and 'exec >' not in session
    (DEST/'session.sh').write_text(session,newline='\n')
    (DEST/'launch.sh').write_text((ROOT/'work/guard-r7/launch.sh').read_text(),newline='\n')
    config=json.loads((ROOT/'work/guard-r7/package/Apps/MinecraftJava/config.json').read_text())
    config.update(label='MC Java AOT',description='Minecraft Java 1.16.5 native ARM64 - hardware test build')
    (DEST/'config.json').write_text(json.dumps(config,indent=2)+'\n')
    with zipfile.ZipFile(HERE/'minecraft-input/jars/1.16.5.jar') as source:
        logging=source.read('log4j2.xml').decode()
    logging=logging.replace(' packages="com.mojang.util"','')
    logging=re.sub(r'\s*<Queue name="ServerGuiConsole">.*?</Queue>','',logging,flags=re.S)
    logging=logging.replace('            <AppenderRef ref="ServerGuiConsole"/>\n','')
    assert '<Queue' not in logging and 'RollingRandomAccessFile' in logging
    (DEST/'log4j-native.xml').write_text(logging,newline='\n')
    print('AOT_APP_TEMPLATE_READY; no executable or installable package claimed')


if __name__=='__main__':main()
