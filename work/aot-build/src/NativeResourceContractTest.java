package brick.nativegame;

import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Collection;
import java.util.function.Predicate;

/** Tests the real Mojang resource API with an on-disk-only test namespace. */
public final class NativeResourceContractTest {
    public static void main(String[] args) throws Exception {
        Path root=Path.of(args[0]);
        for (String directory : new String[]{"assets", "data"}) {
            Files.createDirectories(root.resolve(directory));
            Files.writeString(root.resolve(directory).resolve(".mcassetsroot"), "");
        }
        Files.createDirectories(root.resolve("assets/aot_fixture/models"));
        Files.createDirectories(root.resolve("data/aot_fixture/recipes"));
        Files.writeString(root.resolve("assets/aot_fixture/models/probe.json"), "{\"fixture\":true}");
        Files.writeString(root.resolve("data/aot_fixture/recipes/probe.json"), "{\"recipe\":true}");
        Class<?> packClass=Class.forName("abm"), typeClass=Class.forName("abk"), idClass=Class.forName("vk");
        // Reproduce r3's failure state; only the real adapter may initialize b.
        packClass.getField("b").set(null,null);
        BrickNativeMain.configureResources(root);
        if (packClass.getField("b").get(null)!=BrickNativeMain.class)
            throw new AssertionError("Client resource hook was not initialized");
        Object resources=packClass.getConstructor(String[].class).newInstance((Object)new String[]{"aot_fixture"});
        var list=packClass.getMethod("a",typeClass,String.class,String.class,int.class,Predicate.class);
        var stream=packClass.getMethod("a",typeClass,idClass);
        for (Object type : typeClass.getEnumConstants()) {
            String directory=(String)typeClass.getMethod("a").invoke(type);
            String prefix=directory.equals("assets") ? "models" : "recipes";
            var names=(Collection<?>)list.invoke(resources,type,"aot_fixture",prefix,8,(Predicate<String>)name->name.endsWith(".json"));
            Object expected=idClass.getConstructor(String.class,String.class).newInstance("aot_fixture",prefix+"/probe.json");
            if (!names.contains(expected)) throw new AssertionError("Resource listing "+type);
            try (var input=(InputStream)stream.invoke(resources,type,expected)) {
                String text=new String(input.readAllBytes(),StandardCharsets.UTF_8);
                if (!text.contains("true")) throw new AssertionError("Resource stream "+type);
            }
        }
        System.out.println("MOJANG_PUBLIC_RESOURCE_ROOT_API_PASS");
    }
}
