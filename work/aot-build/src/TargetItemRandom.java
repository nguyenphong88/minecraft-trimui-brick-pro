package brick.nativegame;
import java.util.Random;
import com.oracle.svm.core.annotate.*;
@TargetClass(className="blx")
final class TargetItemRandom {
    @Alias @InjectAccessors(ItemRandomAccess.class) private static Random h;
}
