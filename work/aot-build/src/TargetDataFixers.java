package brick.nativegame;

import com.mojang.datafixers.DataFixer;
import com.oracle.svm.core.annotate.Substitute;
import com.oracle.svm.core.annotate.TargetClass;

/** Native-image-only factory replacement. Original game JAR remains unchanged. */
@TargetClass(className="agb")
final class TargetDataFixers {
    @Substitute
    private static DataFixer b() {
        return PreparedDfu.FIXER;
    }
}
