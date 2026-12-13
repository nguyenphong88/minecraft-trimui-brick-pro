package brick.launch;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.HexFormat;
import java.util.List;

public final class NativeLaunchContractTest {
    interface Checked { void run() throws Exception; }
    static void rejects(Checked action) throws Exception {
        try { action.run(); } catch (IOException expected) { return; }
        throw new AssertionError("Invalid native launch was accepted");
    }
    public static void main(String[] args) throws Exception {
        List<String> game = List.of("--username", "FIXTURE_PLAYER", "--accessToken", "FIXTURE_ONLY_SECRET",
            "--gameDir", "path with spaces/Tiếng Việt", "--server", "net.minecraft.client.main.Main");
        List<String> original = new ArrayList<>(List.of("/app/runtime/java8/bin/java", "-Xms32m", "-Xmx192m",
            "-XX:+UseSerialGC", "-XX:ActiveProcessorCount=2", "-XX:ReservedCodeCacheSize=32m",
            "-XX:ErrorFile=/private/hs_err.log", "-Dorg.lwjgl.glfw.libname=/app/bin/libbrickglfw.so",
            "-Dio.netty.allocator.numDirectArenas=8",
            "-Djava.library.path=/old-natives", "-cp", "/game.jar:/old-lwjgl.jar", "net.minecraft.client.main.Main"));
        original.addAll(game);
        List<String> converted = AotCommand.convert(original, "/app/bin/minecraft-native", "/app/aot-natives");
        if (!converted.subList(converted.size()-game.size(),converted.size()).equals(game))
            throw new AssertionError("Game arguments changed");
        if (converted.contains("-cp") || converted.contains("/game.jar:/old-lwjgl.jar")
            || converted.contains("-Djava.library.path=/old-natives") || converted.contains("-XX:+UseSerialGC"))
            throw new AssertionError("HotSpot command leaked into native launch");
        if (!converted.contains("-Xmx192m") || !converted.contains("-XX:ActiveProcessorCount=2")
            || !converted.contains("-XX:MaxNewSize=16777216")
            || converted.contains("-Dio.netty.allocator.numDirectArenas=8")
            || !converted.contains("-Dio.netty.allocator.numDirectArenas=1")
            || !converted.contains("-Dio.netty.allocator.numHeapArenas=1")
            || !converted.contains("-Dio.netty.allocator.pageSize=8192")
            || !converted.contains("-Dio.netty.allocator.maxOrder=7")
            || !converted.contains("-Dorg.lwjgl.librarypath=/app/aot-natives")
            || converted.stream().noneMatch(a -> a.replace('\\', '/').equals("-Dcom.ibm.icu.impl.ICUBinary.dataPath=/app/icu-data")))
            throw new AssertionError("Native runtime constraints were lost");
        rejects(() -> AotCommand.convert(List.of("java", "-unsupported", "net.minecraft.client.main.Main"), "native", "libs"));
        rejects(() -> AotCommand.convert(List.of("java", "-cp"), "native", "libs"));
        rejects(() -> AotCommand.convert(List.of("java", "OtherMain"), "native", "libs"));
        Path binary = Path.of(args[0]);
        String hash = HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(binary)));
        AotCommand.validateTarget(binary, hash);
        rejects(() -> AotCommand.validateTarget(binary, "0".repeat(64)));
        rejects(() -> AotCommand.validateTarget(binary, null));
        System.out.println("NATIVE_LAUNCH_CONTRACT_PASS");
    }
}
