package brick.nativegame;

import java.util.Random;
import com.oracle.svm.core.annotate.Alias;
import com.oracle.svm.core.annotate.InjectAccessors;
import com.oracle.svm.core.annotate.TargetClass;

@TargetClass(className="aip")
final class TargetDfuRandom {
    @Alias @InjectAccessors(DfuRandomAccess.class)
    private static Random a;
}
