package brick.tools;

import com.google.gson.*;
import com.mojang.datafixers.*;
import com.mojang.datafixers.schemas.Schema;
import com.mojang.datafixers.types.templates.TypeTemplate;
import com.mojang.serialization.Dynamic;
import com.mojang.serialization.JsonOps;
import java.util.Map;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.function.Supplier;

/** No Minecraft world/account data: a tiny schema migration and precache counter. */
public final class DfuMigrationContractTest {
    private static final DSL.TypeReference TYPE=()->"aot_fixture";
    private static final class FixtureSchema extends Schema {
        FixtureSchema(int version,Schema parent) { super(version,parent); }
        @Override public Map<String,Supplier<TypeTemplate>> registerEntities(Schema schema) { return Map.of(); }
        @Override public Map<String,Supplier<TypeTemplate>> registerBlockEntities(Schema schema) { return Map.of(); }
        @Override public void registerTypes(Schema schema,Map<String,Supplier<TypeTemplate>> entities,Map<String,Supplier<TypeTemplate>> blocks) {
            schema.registerType(true,TYPE,DSL::remainder);
        }
    }
    public static void main(String[] args) {
        DataFixerBuilder builder=new DataFixerBuilder(1);
        builder.addSchema(0,FixtureSchema::new);
        Schema next=builder.addSchema(1,FixtureSchema::new);
        builder.addFixer(new DataFix(next,false) {
            @Override protected TypeRewriteRule makeRule() {
                return fixTypeEverywhere("fixture-rename",DSL.remainderType(),ops->value->{
                    var old=value.get("old").result();
                    return old.isPresent()?value.remove("old").set("new",old.get()):value;
                });
            }
        });
        AtomicInteger submitted=new AtomicInteger();
        DataFixer fixer=builder.build(task->submitted.incrementAndGet());
        boolean lazy=args.length>0 && args[0].equals("lazy");
        if (lazy?submitted.get()!=0:submitted.get()==0) throw new AssertionError("Precache task count "+submitted);
        JsonElement json=new JsonParser().parse("{\"old\":\"value\",\"kept\":7}");
        Dynamic<JsonElement> input=new Dynamic<>(JsonOps.INSTANCE,json);
        JsonObject migrated=fixer.update(TYPE,input,0,1).getValue().getAsJsonObject();
        if (migrated.has("old") || !migrated.get("new").getAsString().equals("value") || migrated.get("kept").getAsInt()!=7)
            throw new AssertionError("Migration output "+migrated);
        if (fixer.update(TYPE,input,1,1)!=input || fixer.update(TYPE,input,1,0)!=input)
            throw new AssertionError("Same-version/downgrade passthrough changed");
        JsonElement missing=new JsonParser().parse("{\"kept\":7}");
        if (!fixer.update(TYPE,new Dynamic<>(JsonOps.INSTANCE,missing),0,1).getValue().equals(missing))
            throw new AssertionError("Unrelated data changed");
        System.out.println("DFU_MIGRATION_CONTRACT_PASS mode="+(lazy?"lazy":"original")+" precache_tasks="+submitted.get());
    }
}
