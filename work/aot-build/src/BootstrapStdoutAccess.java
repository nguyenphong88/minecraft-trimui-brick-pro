package brick.nativegame;
import java.io.PrintStream;
/** Original process stdout, captured before original bootstrap wraps streams. */
public final class BootstrapStdoutAccess {
    public static PrintStream get(){return RuntimeHolder.value;}
    public static void set(PrintStream value){RuntimeHolder.value=value;}
    static final class RuntimeHolder {static PrintStream value=System.out;}
}
