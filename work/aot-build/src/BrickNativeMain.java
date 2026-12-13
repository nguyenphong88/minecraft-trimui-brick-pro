package brick.nativegame;

import java.io.IOException;
import java.net.URI;
import java.nio.file.FileSystem;
import java.nio.file.FileSystemNotFoundException;
import java.nio.file.FileSystems;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;

/** Optional native resource adapter for the exact, pinned 1.16.5 client.
 * The public VanillaPackResources.generatedDir hook preserves Mojang's loader.
 * Both public development-resource hooks are required: generatedDir and
 * clientObject. Vanilla dereferences clientObject whenever generatedDir is set.
 */
public final class BrickNativeMain {
    static void configureResources(Path path) throws Exception {
        Path root=path.toAbsolutePath().normalize();
        for (String directory : new String[]{"assets", "data"}) {
            if (!Files.isRegularFile(root.resolve(directory).resolve(".mcassetsroot")))
                throw new IOException("Incomplete native resource root");
        }
        Class<?> resources=Class.forName("abm");
        resources.getField("a").set(null,root);
        resources.getField("b").set(null,BrickNativeMain.class);
    }

    public static void main(String[] args) throws Exception {
        if (!"runtime".equals(System.getProperty("org.graalvm.nativeimage.imagecode")))
            throw new IllegalStateException("This entry point requires a native image");
        String logging=System.getProperty("log4j.configurationFile");
        if (logging==null || !Files.isRegularFile(Path.of(logging)))
            throw new IOException("Missing native logging configuration");
        // Prepared DFU classes may have initialized a console logger at build
        // time. Apply this process's app configuration and log directory now.
        org.apache.logging.log4j.core.config.Configurator.reconfigure(Path.of(logging).toUri());
        System.out.println("BRICK_AOT_RUNTIME_LOGGING_READY");
        URI resources=URI.create("resource:/");
        FileSystem filesystem;
        try { filesystem=FileSystems.getFileSystem(resources); }
        catch (FileSystemNotFoundException missing) {
            filesystem=FileSystems.newFileSystem(resources,Map.of("create","true"));
        }
        // Keep lookups inside the image filesystem, away from account/world files.
        configureResources(filesystem.getPath("/"));
        System.out.println("BRICK_AOT_RESOURCES_READY");
        if (args.length==1 && args[0].equals("--brick-resource-check")) {
            EmbeddedResourceContract.verify();
            return;
        }
        if (args.length==1 && args[0].equals("--brick-authlib-json-check")) {
            AuthlibJsonContract.main(new String[0]);
            return;
        }
        if (args.length==1 && args[0].equals("--brick-dfu-check")) {
            PreparedDfuNativeContract.main(new String[0]);
            return;
        }
        if (args.length==1 && args[0].equals("--brick-netty-local-check")) {
            NativeNettyContract.main(new String[0]);
            return;
        }
        if(args.length==1 && args[0].equals("--brick-bootstrap-check")) {
            BootstrapNativeContract.main(new String[0]);return;
        }
        if(!PreparedBootstrap.READY)throw new IllegalStateException("Native registries missing");
        BootstrapStdoutAccess.get();
        var streams=Class.forName("vm").getDeclaredMethod("d");streams.setAccessible(true);streams.invoke(null);
        Runtime.getRuntime().addShutdownHook(new Thread(VertexDataInterner::report,"BrickQuadStats"));
        net.minecraft.client.main.Main.main(args);
    }
}
