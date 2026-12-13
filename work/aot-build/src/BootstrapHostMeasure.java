package brick.tools;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.HexFormat;
/** Original pinned bootstrap, no launcher, account, world, graphics or network. */
public final class BootstrapHostMeasure {
    static long used() throws Exception {
        for (int i=0;i<4;i++) { System.gc();Thread.sleep(60); }
        return (Runtime.getRuntime().totalMemory()-Runtime.getRuntime().freeMemory())/1024;
    }
    static int count(Object value) {
        int n=0;for (Object element:(Iterable<?>)value) { if(element==null)throw new AssertionError("Null registry entry");n++; }
        return n;
    }
    static String hash(Object value) throws Exception {
        MessageDigest digest=MessageDigest.getInstance("SHA-256");int id=0;
        for(Object entry:(Iterable<?>)value)digest.update((id++ +"|"+entry+"\n").getBytes(StandardCharsets.UTF_8));
        return HexFormat.of().formatHex(digest.digest());
    }
    public static void main(String[] args) throws Exception {
        PrintStream out=System.out,err=System.err;
        Class.forName("w").getMethod("a").invoke(null);
        long baseline=used();
        if (args.length==0) {
            Object fixer=Class.forName("brick.nativegame.PreparedDfu").getField("FIXER").get(null);
            if (fixer==null)throw new AssertionError("Missing DFU");
        }
        long dfu=used();
        try { Class.forName("vm").getMethod("a").invoke(null); }
        finally { System.setOut(out);System.setErr(err); }
        long bootstrap=used();
        int blocks=count(Class.forName("gm").getField("Q").get(null));
        int items=count(Class.forName("gm").getField("T").get(null));
        int states=count(Class.forName("buo").getField("m").get(null));
        System.out.println("ORIGINAL_BOOTSTRAP_HOST_COUNTS blocks="+blocks+" items="+items+" states="+states);
        System.out.println("BOOTSTRAP_HEAP_KIB baseline="+baseline+" dfu="+dfu+" bootstrap="+bootstrap+" registry_delta="+(bootstrap-dfu));
        System.out.println("REGISTRY_ORDER_CONTENT_SHA256 blocks="+hash(Class.forName("gm").getField("Q").get(null))+
            " items="+hash(Class.forName("gm").getField("T").get(null))+" states="+hash(Class.forName("buo").getField("m").get(null)));
        System.out.println("ORIGINAL_BOOTSTRAP_HOST_MEASURE_PASS");
    }
}
