package brick.launch;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.util.List;
import java.util.Map;

public final class ExecBridge {
    private static native void replace(byte[][] command, byte[][] environment, byte[] directory) throws IOException;

    private static byte[] utf8(String value) throws IOException {
        if (value.indexOf('\0') >= 0) throw new IOException("Invalid process string");
        return value.getBytes(StandardCharsets.UTF_8);
    }

    public static Process start(ProcessBuilder builder) throws IOException {
        List<String> command = builder.command();
        if (!command.contains("net.minecraft.client.main.Main")) return builder.start();
        String expected = System.getenv("BRICK_EXEC_JAVA");
        String library = System.getenv("BRICK_EXEC_LIB");
        if (expected == null || library == null || command.isEmpty()
            || !Path.of(command.get(0)).toRealPath().equals(Path.of(expected).toRealPath())) {
            throw new IOException("Minecraft JVM does not match the configured native runtime");
        }
        if (builder.redirectInput() != ProcessBuilder.Redirect.INHERIT
            || builder.redirectOutput() != ProcessBuilder.Redirect.INHERIT
            || builder.redirectError() != ProcessBuilder.Redirect.INHERIT) {
            throw new IOException("Exec transition requires inherited standard streams");
        }
        String nativeBinary = System.getenv("BRICK_EXEC_NATIVE");
        String nativeLibraryDirectory = null;
        if (nativeBinary != null) {
            String appRoot = System.getenv("BRICK_APP_ROOT");
            String expectedHash = System.getenv("BRICK_NATIVE_SHA256");
            if (appRoot == null) throw new IOException("Missing AOT app root");
            Path app = Path.of(appRoot).toRealPath();
            Path binary = Path.of(nativeBinary).toRealPath();
            if (!binary.equals(app.resolve("bin/minecraft-native").toRealPath()))
                throw new IOException("Unexpected AOT executable location");
            AotCommand.validateTarget(binary, expectedHash);
            nativeLibraryDirectory = app.resolve("aot-natives").toString();
            command = AotCommand.convert(command, binary.toString(), nativeLibraryDirectory);
            System.err.println("BRICK_AOT_TARGET_READY");
        }
        byte[][] argv = new byte[command.size()][];
        for (int i = 0; i < command.size(); i++) argv[i] = utf8(command.get(i));
        Map<String, String> env = builder.environment();
        if (nativeLibraryDirectory != null) {
            // SVM's libjava/libjvm sidecars must not shadow HotSpot while the
            // official authentication launcher is still running. Apply this
            // search path only to the replacement AOT process.
            String inherited = env.get("LD_LIBRARY_PATH");
            env.put("LD_LIBRARY_PATH", nativeLibraryDirectory
                + (inherited == null || inherited.isEmpty() ? "" : ":" + inherited));
        }
        byte[][] envp = new byte[env.size()][];
        int index = 0;
        for (Map.Entry<String, String> entry : env.entrySet()) {
            envp[index++] = utf8(entry.getKey() + "=" + entry.getValue());
        }
        byte[] directory = builder.directory() == null ? null : utf8(builder.directory().getAbsolutePath());
        System.load(library);
        System.err.println("BRICK_EXEC_REPLACING_LAUNCHER");
        replace(argv, envp, directory);
        throw new IOException("Exec returned without an error");
    }
}
