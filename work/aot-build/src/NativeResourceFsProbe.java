import java.net.URI;
import java.nio.file.*;
import java.util.Map;

/** Synthetic embedded resource traversal, matching the AOT adapter's NIO path. */
public final class NativeResourceFsProbe {
    public static void main(String[] args) throws Exception {
        if (!"runtime".equals(System.getProperty("org.graalvm.nativeimage.imagecode")))
            throw new AssertionError("Not a native executable");
        URI uri=URI.create("resource:/");
        FileSystem fs;
        try { fs=FileSystems.getFileSystem(uri); }
        catch (FileSystemNotFoundException absent) { fs=FileSystems.newFileSystem(uri,Map.of("create","true")); }
        Path root=fs.getPath("/");
        if (!Files.isRegularFile(root.resolve("assets/.mcassetsroot"))
            || !Files.isRegularFile(root.resolve("data/.mcassetsroot"))) throw new AssertionError("Missing roots");
        Path item=root.resolve("assets/aot_fixture/textures/probe.txt");
        if (!Files.readString(item).equals("fixture-only\n")) throw new AssertionError("Read failed");
        try (var paths=Files.walk(root.resolve("assets"))) {
            if (paths.filter(Files::isRegularFile).count()!=2) throw new AssertionError("Walk failed");
        }
        if (Files.exists(root.resolve("../../data/launcher-private"))) throw new AssertionError("Escaped image filesystem");
        System.out.println("NATIVE_RESOURCE_FILESYSTEM_READ_WALK_ISOLATION_PASS");
    }
}
