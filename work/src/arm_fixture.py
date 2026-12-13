"""Build and boot a disposable Cortex-A53 guest with selected Stock userspace."""

import argparse
import gzip
import hashlib
from pathlib import Path
import re
import stat
import subprocess
import tarfile


WORK = Path(__file__).resolve().parents[1]
STOCK = WORK / "stock-ref"
REFERENCE = Path("E:/casino-99/analysis")
KERNEL = REFERENCE / "trimui-arm-smoke/debian-arm64-linux"
QEMU = REFERENCE / "tools/qemu-win/qemu-system-aarch64.exe"
FILE = stat.S_IFREG | 0o755
DIR = stat.S_IFDIR | 0o755
LINK = stat.S_IFLNK | 0o777
HASHES = {
    "8": "5669548cd06075421e2c1f8c9e9430f4f5c25179f1a72ed3bb25358f8070ad74",
    "25": "c6161dcfb365024fbfbcda265343d562d6f821c78dd8e7aeaeaf294893f6ff8b",
}


def file_hash(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


class Cpio:
    def __init__(self, stream):
        self.stream = stream
        self.names = set()

    def put(self, name, mode, data=b"", dev=(0, 0)):
        parent = name.rpartition("/")[0]
        if parent and parent not in self.names:
            self.put(parent, DIR)
        if name in self.names and mode == DIR:
            return
        if name in self.names:
            raise ValueError(f"Duplicate {name}")
        self.names.add(name)
        name = name.encode("utf-8") + b"\x00"
        fields = (len(self.names), mode, 0, 0, 1, 0, len(data), 0, 0, *dev, len(name), 0)
        self.stream.write(b"070701" + "".join(f"{value:08x}" for value in fields).encode())
        self.stream.write(name)
        self.stream.write(b"\0" * (-(110 + len(name)) % 4))
        self.stream.write(data)
        self.stream.write(b"\0" * (-len(data) % 4))

    def add(self, name, file):
        self.put(name, FILE, file.read_bytes())

    def java(self, major):
        path = WORK / f"temurin{major}-arm64.tar.gz"
        if file_hash(path) != HASHES[major]:
            raise ValueError(f"Unverified archive {path}")
        with tarfile.open(path) as archive:
            for item in archive:
                relative = item.name.partition("/")[2]
                if not relative or relative.startswith("man/"):
                    continue
                target = "jre/" + relative
                if item.isdir():
                    self.put(target, DIR)
                elif item.issym():
                    self.put(target, LINK, item.linkname.encode())
                elif item.isfile():
                    self.put(target, FILE, archive.extractfile(item).read())
                else:
                    raise ValueError(item.name)


STOCK_LIBS = {
    "lib/ld-linux-aarch64.so.1": "lib/ld-2.33.so",
    "lib/libc.so.6": "lib/libc-2.33.so",
    "lib/libdl.so.2": "lib/libdl-2.33.so",
    "lib/libm.so.6": "lib/libm-2.33.so",
    "lib/libpthread.so.0": "lib/libpthread-2.33.so",
    "lib/libresolv.so.2": "lib/libresolv-2.33.so",
    "lib/librt.so.1": "lib/librt-2.33.so",
    "lib/libgcc_s.so.1": "lib/libgcc_s.so.1",
    "usr/lib/libstdc++.so.6": "usr/lib/libstdc++.so.6.0.28",
    "usr/lib/libz.so.1": "usr/lib/libz.so.1.2.8",
    "usr/trimui/lib/libSDL2-2.0.so.0": "usr/trimui/lib/libSDL2-2.0.so.0.3000.8",
}

INIT = """#!/bin/sh
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t sysfs sysfs /sys
/bin/busybox mount -t devtmpfs devtmpfs /dev
/bin/busybox --install -s /bin
export PATH=/bin
export HOME=/tmp TMPDIR=/tmp LC_ALL=C
export LD_LIBRARY_PATH=/usr/trimui/lib:/usr/lib:/lib
uname -m
head -n 3 /proc/meminfo
/jre/bin/java -version
echo "JAVA_VERSION_STATUS=$?"
/jre/bin/java -XX:+UseSerialGC -Xms48m -Xmx256m -cp /test RuntimeSmoke
echo "JAVA_PROGRAM_STATUS=$?"
{extra}
echo ARM64_FIXTURE_DONE
sync
poweroff -f
"""


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("major", choices=HASHES)
    args = parser.parse_args()
    if file_hash(KERNEL) != "84b9c190bb4589c4a9527e3191fec051f9f115e88f0a3e8afae96ba0dfb4dfef":
        raise ValueError("ARM64 kernel checksum mismatch")
    extra = ""
    archive = WORK / f"fixture-{args.major}.cpio.gz"
    log = WORK / f"arm64-java{args.major}.log"
    with gzip.open(archive, "wb", compresslevel=4) as output:
        cpio = Cpio(output)
        cpio.add("bin/busybox", REFERENCE / "tg4040-stock/rootfs/bin/busybox")
        cpio.put("bin/sh", LINK, b"busybox")
        for name, source in STOCK_LIBS.items():
            cpio.add(name, STOCK / source)
        cpio.add("lib/libcrypt.so.1", REFERENCE / "scratch/hoyle-stock-busybox/lib/libcrypt-2.33.so")
        for directory in ("dev", "proc", "sys", "tmp", "etc"):
            cpio.put(directory, DIR)
        cpio.put("dev/console", stat.S_IFCHR | 0o600, dev=(5, 1))
        cpio.java(args.major)
        cpio.add("test/RuntimeSmoke.class", WORK / "classes/RuntimeSmoke.class")
        if args.major == "8":
            cpio.add("test/NativeSmoke.class", WORK / "classes/NativeSmoke.class")
            for path in WORK.glob("lwjgl*-3.3.2*.jar"):
                cpio.add("test/" + path.name, path)
            software = REFERENCE / "scratch/sdl2308-arm64-software/libSDL2-2.0.so.0"
            cpio.add("test/sdl/libSDL2-2.0.so.0", software)
            app = WORK / "package/Apps/MinecraftJava"
            for path in app.rglob("*"):
                if path.is_file():
                    cpio.add("sd/Apps/MinecraftJava/" + path.relative_to(app).as_posix(), path)
            extra = """unset DISPLAY WAYLAND_DISPLAY
/jre/bin/java -XX:+UseSerialGC -Xmx96m -cp '/test:/test/*' NativeSmoke
echo "GLFW_STATUS=$?"
cd /sd/Apps/MinecraftJava
./launch.sh --check
echo "SD_APP_STATUS=$?"
LD_LIBRARY_PATH=/test/sdl:$LD_LIBRARY_PATH SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy \
    ./bin/brick-ui --fixture
echo "SD_UI_STATUS=$?"
"""
        cpio.add("init", WORK / "fixture-init")
        cpio.put("test-init", FILE, INIT.format(extra=extra).encode())
        cpio.put("TRAILER!!!", 0)
    with log.open("wb") as stream:
        result = subprocess.run(
            [QEMU, "-machine", "virt,accel=tcg", "-cpu", "cortex-a53", "-m", "1024",
             "-smp", "4", "-nodefaults", "-display", "none", "-serial", "stdio",
             "-nic", "none", "-no-reboot", "-kernel", KERNEL, "-initrd", archive,
             "-append", "console=ttyAMA0 panic=1 rdinit=/init quiet"],
            stdin=subprocess.DEVNULL, stdout=stream, stderr=subprocess.STDOUT,
            timeout=125, check=False,
        )
    evidence = log.read_text(errors="replace")
    print(evidence)
    if result.returncode or not re.search(r"\bARM64_FIXTURE_DONE\b", evidence):
        raise SystemExit("ARM64 fixture failure")


if __name__ == "__main__":
    main()
