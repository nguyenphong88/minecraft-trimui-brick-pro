package brick.nativegame;
import java.io.PrintStream;
/** Build-time execution of the original vanilla registry bootstrap. */
public final class PreparedBootstrap {
    public static final boolean READY=prepare();
    private static boolean prepare() {
        PrintStream out=System.out,err=System.err;
        try {
            if(PreparedDfu.FIXER==null)throw new AssertionError("Missing prepared DFU");
            Class.forName("vm").getMethod("a").invoke(null);
            RegistryContract.verify();
            return true;
        } catch(Exception error) {throw new ExceptionInInitializerError(error);}
        finally {System.setOut(out);System.setErr(err);}
    }
}
