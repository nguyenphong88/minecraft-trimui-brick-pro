package brick.nativegame;
import org.graalvm.nativeimage.hosted.Feature;
/** Execute the original registry/bootstrap order before metadata analysis. */
public final class NativeBootstrapFeature implements Feature {
    @Override public void duringSetup(DuringSetupAccess access) {
        if(!PreparedBootstrap.READY)throw new IllegalStateException("Original bootstrap did not finish");
        System.out.println("BRICK_NATIVE_BOOTSTRAP_FEATURE_READY");
    }
}
