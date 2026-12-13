package brick.tools;

import com.google.gson.*;
import com.mojang.bridge.game.GameVersion;
import com.mojang.datafixers.DataFixer;
import com.mojang.datafixers.DSL;
import com.mojang.serialization.Dynamic;
import com.mojang.serialization.JsonOps;

/** Real 1.16.5 schemas, synthetic legacy data, no world/account/graphics. */
public final class MinecraftDfuContractTest {
    public static void main(String[] args) throws Exception {
        GameVersion version=(GameVersion)Class.forName("w").getMethod("a").invoke(null);
        long start=System.nanoTime();
        DataFixer fixer=(DataFixer)Class.forName("agb").getMethod("a").invoke(null);
        System.out.println("MC_DFU_INIT_MS="+(System.nanoTime()-start)/1_000_000+" DATA_VERSION="+version.getWorldVersion());
        DSL.TypeReference item=(DSL.TypeReference)Class.forName("akn").getField("l").get(null);
        JsonElement old=new JsonParser().parse("{\"id\":\"minecraft:grass\",\"Count\":1,\"Damage\":0}");
        start=System.nanoTime();
        JsonObject converted=fixer.update(item,new Dynamic<>(JsonOps.INSTANCE,old),1343,version.getWorldVersion()).getValue().getAsJsonObject();
        if (!converted.get("id").getAsString().equals("minecraft:grass_block") || converted.get("Count").getAsInt()!=1)
            throw new AssertionError("Legacy item migration "+converted);
        JsonElement current=new JsonParser().parse("{\"id\":\"minecraft:stone\",\"Count\":3}");
        Dynamic<JsonElement> input=new Dynamic<>(JsonOps.INSTANCE,current);
        if (fixer.update(item,input,version.getWorldVersion(),version.getWorldVersion())!=input)
            throw new AssertionError("Current data passthrough changed");
        DSL.TypeReference entity=(DSL.TypeReference)Class.forName("akn").getField("p").get(null);
        JsonElement oldEntity=new JsonParser().parse("{\"id\":\"minecraft:zombie_pigman\",\"Health\":20,\"aot_fixture_kept\":7}");
        JsonObject convertedEntity=fixer.update(entity,new Dynamic<>(JsonOps.INSTANCE,oldEntity),2230,version.getWorldVersion()).getValue().getAsJsonObject();
        if (!convertedEntity.get("id").getAsString().equals("minecraft:zombified_piglin")
            || convertedEntity.get("Health").getAsInt()!=20 || convertedEntity.get("aot_fixture_kept").getAsInt()!=7)
            throw new AssertionError("Legacy entity migration "+convertedEntity);
        DSL.TypeReference block=(DSL.TypeReference)Class.forName("akn").getField("m").get(null);
        // Actual schema 1490 installs Rename melon_block; grass block-state names
        // before flattening are not the same representation as old item IDs.
        JsonElement oldBlock=new JsonParser().parse("{\"Name\":\"minecraft:melon_block\",\"aot_fixture_kept\":7}");
        JsonObject convertedBlock=fixer.update(block,new Dynamic<>(JsonOps.INSTANCE,oldBlock),1489,version.getWorldVersion()).getValue().getAsJsonObject();
        if (!convertedBlock.get("Name").getAsString().equals("minecraft:melon")
            || convertedBlock.get("aot_fixture_kept").getAsInt()!=7)
            throw new AssertionError("Legacy block migration "+convertedBlock);
        System.out.println("MINECRAFT_1165_DFU_LEGACY_ITEM_ENTITY_BLOCK_PASS mode="+(args.length>0?args[0]:"unspecified")+" MIGRATION_MS="+(System.nanoTime()-start)/1_000_000);
    }
}
