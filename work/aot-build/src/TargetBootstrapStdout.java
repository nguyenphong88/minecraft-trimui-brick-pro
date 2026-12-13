package brick.nativegame;
import java.io.PrintStream;
import com.oracle.svm.core.annotate.*;
@TargetClass(className="vm")
final class TargetBootstrapStdout {
    @Alias @InjectAccessors(BootstrapStdoutAccess.class) private static PrintStream a;
}
