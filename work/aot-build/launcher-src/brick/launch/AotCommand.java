package brick.launch;

import java.io.IOException;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.ArrayList;
import java.util.HexFormat;
import java.util.List;

final class AotCommand {
    private static final String MAIN = "net.minecraft.client.main.Main";

    static void validateTarget(Path binary, String expected) throws IOException {
        if (expected == null || !expected.matches("[0-9a-f]{64}"))
            throw new IOException("Missing AOT executable checksum");
        try (InputStream stream = Files.newInputStream(binary)) {
            MessageDigest digest = MessageDigest.getInstance("SHA-256");
            byte[] header = stream.readNBytes(20);
            if (header.length != 20 || header[0] != 0x7f || header[1] != 'E' || header[2] != 'L'
                || header[3] != 'F' || header[4] != 2 || header[5] != 1
                || (header[18] & 255) != 183 || header[19] != 0)
                throw new IOException("Wrong native game architecture");
            digest.update(header);
            byte[] buffer = new byte[65536];
            for (int count; (count = stream.read(buffer)) >= 0;) digest.update(buffer, 0, count);
            if (!HexFormat.of().formatHex(digest.digest()).equals(expected))
                throw new IOException("AOT executable checksum mismatch");
        } catch (NoSuchAlgorithmException impossible) {
            throw new IOException("SHA-256 unavailable", impossible);
        }
    }

    static List<String> convert(List<String> javaCommand, String binary, String nativeDirectory) throws IOException {
        if (javaCommand.size() < 2) throw new IOException("Incomplete game command");
        List<String> result = new ArrayList<>();
        result.add(binary);
        int position = 1;
        boolean foundMain = false;
        while (position < javaCommand.size()) {
            String argument = javaCommand.get(position++);
            if (argument.equals(MAIN)) { foundMain = true; break; }
            if (argument.equals("-cp") || argument.equals("-classpath") || argument.equals("--class-path")) {
                if (position >= javaCommand.size()) throw new IOException("Missing Java classpath");
                position++;
            } else if (argument.startsWith("-Djava.library.path=") || argument.startsWith("-Dorg.lwjgl.librarypath=")
                       || argument.startsWith("-Dlog4j.configurationFile=") || argument.startsWith("-Djava.io.tmpdir=")
                       || argument.startsWith("-Djna.tmpdir=") || argument.startsWith("-Dorg.lwjgl.system.SharedLibraryExtractPath=")) {
                // The image was built with a pinned LWJGL ABI; do not use old extracted JNI libraries.
            } else if (argument.startsWith("-Dio.netty.allocator.numDirectArenas=") || argument.startsWith("-Dio.netty.allocator.numHeapArenas=")
                       || argument.startsWith("-Dio.netty.allocator.pageSize=") || argument.startsWith("-Dio.netty.allocator.maxOrder=")) {
                // Native memory budget is pinned below for the device candidate.
            } else if (argument.startsWith("-D") && argument.length() > 2) {
                result.add(argument);
            } else if (argument.matches("-Xm[sx][1-9][0-9]*[kKmMgG]?")) {
                result.add(argument);
            } else if (argument.matches("-XX:ActiveProcessorCount=[1-9][0-9]*")) {
                result.add(argument);
            } else if (argument.equals("-XX:+UseSerialGC") || argument.startsWith("-XX:ReservedCodeCacheSize=")
                       || argument.startsWith("-XX:ErrorFile=")) {
                // Serial GC is selected at image build time; HotSpot JIT/error-file options do not apply.
            } else {
                throw new IOException("Unsupported Java option for the native game");
            }
        }
        if (!foundMain) throw new IOException("Unexpected game entry class");
        result.add("-XX:MaxNewSize=16777216");
        result.add("-Dio.netty.allocator.numDirectArenas=1");
        result.add("-Dio.netty.allocator.numHeapArenas=1");
        result.add("-Dio.netty.allocator.pageSize=8192");
        result.add("-Dio.netty.allocator.maxOrder=7");
        result.add("-Djava.library.path=" + nativeDirectory);
        result.add("-Dorg.lwjgl.librarypath=" + nativeDirectory);
        result.add("-Djava.awt.headless=true");
        Path app = Path.of(nativeDirectory).getParent();
        result.add("-Dcom.ibm.icu.impl.ICUBinary.dataPath=" + app.resolve("icu-data"));
        result.add("-Djava.io.tmpdir=" + app.resolve("data/tmp"));
        result.add("-Djna.tmpdir=" + app.resolve("data/tmp"));
        result.add("-Dorg.lwjgl.system.SharedLibraryExtractPath=" + app.resolve("data/tmp/lwjgl"));
        result.add("-Dlog4j.configurationFile=" + Path.of(nativeDirectory).getParent().resolve("log4j-native.xml"));
        result.addAll(javaCommand.subList(position, javaCommand.size()));
        return result;
    }
}
