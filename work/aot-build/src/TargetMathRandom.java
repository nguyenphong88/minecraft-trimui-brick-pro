package brick.nativegame;

import java.util.Random;
import com.oracle.svm.core.annotate.Alias;
import com.oracle.svm.core.annotate.InjectAccessors;
import com.oracle.svm.core.annotate.TargetClass;

@TargetClass(className="afm")
final class TargetMathRandom {
    @Alias @InjectAccessors(MathRuntimeRandomAccess.class)
    private static Random c;
}
