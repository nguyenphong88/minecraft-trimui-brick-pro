package brick.tools;

import brick.nativegame.PreparedDfu;
import com.mojang.datafixers.DataFixer;

public final class PreparedDfuHostContract {
    private static long used() throws InterruptedException {
        System.gc();Thread.sleep(100);
        return Runtime.getRuntime().totalMemory()-Runtime.getRuntime().freeMemory();
    }
    public static void main(String[] args) throws Exception {
        long before=used(),started=System.nanoTime();
        DataFixer prepared=PreparedDfu.FIXER;
        System.out.println("PREPARED_DFU_INIT_MS="+(System.nanoTime()-started)/1_000_000);
        long after=used();
        if (prepared!=Class.forName("agb").getMethod("a").invoke(null))
            throw new AssertionError("Host precomputation duplicated the original fixer");
        System.out.println("PREPARED_DFU_LIVE_HEAP_DELTA_KIB="+(after-before)/1024);
        MinecraftDfuContractTest.main(new String[]{"prepared-original-fixer"});
        System.out.println("PREPARED_ORIGINAL_MINECRAFT_DFU_HOST_PASS");
    }
}
