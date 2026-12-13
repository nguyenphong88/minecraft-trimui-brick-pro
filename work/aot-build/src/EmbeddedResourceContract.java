package brick.nativegame;

import java.io.InputStream;
import java.security.MessageDigest;
import java.util.Collection;
import java.util.HexFormat;
import java.util.function.Predicate;

/** Exercise the actual Mojang resource API inside the exact full native image. */
public final class EmbeddedResourceContract {
    public static void verify() throws Exception {
        Class<?> pack=Class.forName("abm"),kind=Class.forName("abk"),id=Class.forName("vk");
        Object resources=pack.getConstructor(String[].class).newInstance((Object)new String[]{"minecraft"});
        var list=pack.getMethod("a",kind,String.class,String.class,int.class,Predicate.class);
        var open=pack.getMethod("a",kind,id);
        for (Object type:kind.getEnumConstants()) {
            boolean client=kind.getMethod("a").invoke(type).equals("assets");
            String prefix=client?"textures/block":"recipes";
            String path=client?"textures/block/stone.png":"recipes/stone_pickaxe.json";
            String expected=client?"0096954ee757a2184f96e5e300953a6c41855ee49e8e5ad90aeeb0444953fd9d"
                :"a65682e5c5e34002d12b2256531fe5b0b647752f778d4fa5171a47cb5f0d3db2";
            Object key=id.getConstructor(String.class,String.class).newInstance("minecraft",path);
            Collection<?> names=(Collection<?>)list.invoke(resources,type,"minecraft",prefix,8,(Predicate<String>)name->true);
            if (!names.contains(key)) throw new AssertionError("Native resource listing missing "+path);
            try (InputStream stream=(InputStream)open.invoke(resources,type,key)) {
                String hash=HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(stream.readAllBytes()));
                if (!hash.equals(expected)) throw new AssertionError("Native resource bytes differ "+path);
            }
        }
        System.out.println("MINECRAFT_NATIVE_CLIENT_SERVER_RESOURCE_LIST_READ_SHA256_PASS");
    }
}
