package brick.nativegame;

import com.mojang.datafixers.DataFixer;

/** Prepared only during AOT image construction; original rules and schemas. */
public final class PreparedDfu {
    public static final DataFixer FIXER=prepare();
    private PreparedDfu() { }
    private static DataFixer prepare() {
        try {
            Object version=Class.forName("w").getMethod("a").invoke(null);
            int dataVersion=((com.mojang.bridge.game.GameVersion)version).getWorldVersion();
            if (dataVersion!=2586) throw new IllegalStateException("Pinned1.16.5 data version required");
            DataFixer fixer=(DataFixer)Class.forName("agb").getMethod("a").invoke(null);
            var schema=fixer.getSchema(25860);
            if (schema==null) throw new IllegalStateException("Missing current schema");
            for (String field : new String[]{"l","p","m"}) {
                var reference=(com.mojang.datafixers.DSL.TypeReference)Class.forName("akn").getField(field).get(null);
                if (schema.getType(reference)==null) throw new IllegalStateException("Missing current type");
            }
            System.out.println("BRICK_DFU_PREPARED_AT_IMAGE_BUILD dataVersion=2586");
            return fixer;
        } catch (ReflectiveOperationException failure) {
            throw new ExceptionInInitializerError(failure);
        }
    }
}
