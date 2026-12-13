package brick.nativegame;

import java.nio.file.FileSystems;
import java.nio.file.Path;

public final class ResourceAdapterHostContract {
    public static void main(String[] args) throws Exception {
        try (var fs=FileSystems.newFileSystem(Path.of(args[0]))) {
            Class.forName("abm").getField("b").set(null,null);
            BrickNativeMain.configureResources(fs.getPath("/"));
            EmbeddedResourceContract.verify();
        }
        System.out.println("MOJANG_REAL_JAR_VIRTUAL_FS_ADAPTER_PASS");
    }
}
