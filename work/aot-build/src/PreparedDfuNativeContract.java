package brick.nativegame;

public final class PreparedDfuNativeContract {
    public static void main(String[] args) throws Exception {
        Object actual=Class.forName("agb").getMethod("a").invoke(null);
        if (actual!=PreparedDfu.FIXER) throw new AssertionError("Native factory did not reuse image fixer");
        var random=DfuRandomAccess.get();
        if (random!=DfuRandomAccess.get()) throw new AssertionError("Runtime RNG not reused");
        for (int i=0;i<32;i++) { int n=random.nextInt(6);if (n<0 || n>=6) throw new AssertionError("Villager RNG range"); }
        System.out.println("DFU_RUNTIME_RANDOM_ACCESSOR_PASS");
        Class<?> math=Class.forName("afm");
        var seeded=new java.util.Random(12345L);
        Object expected=math.getMethod("a",java.util.Random.class).invoke(null,seeded);
        MathRuntimeRandomAccess.get().setSeed(12345L);
        Object generated=math.getMethod("a").invoke(null);
        MathRuntimeRandomAccess.set(new java.util.Random());
        if (!expected.equals(generated)) throw new AssertionError("Original Mth UUID method did not use runtime RNG accessor");
        System.out.println("ORIGINAL_MTH_UUID_RUNTIME_RANDOM_ACCESSOR_PASS");
        brick.tools.MinecraftDfuContractTest.main(new String[]{"native-prepared-fixer"});
        System.out.println("MINECRAFT_PREPARED_DFU_CURRENT_AND_LEGACY_PASS");
    }
}
