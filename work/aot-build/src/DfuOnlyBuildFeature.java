package brick.nativegame;
import org.graalvm.nativeimage.hosted.Feature;
/** Keep proven DFU image data; leave the original game registry bootstrap runtime. */
public final class DfuOnlyBuildFeature implements Feature {
    @Override public void duringSetup(DuringSetupAccess access) {
        if(PreparedDfu.FIXER==null)throw new IllegalStateException("Prepared DFU missing");
        System.out.println("BRICK_DFU_ONLY_BUILD_FEATURE_READY_REGISTRIES_RUNTIME");
    }
}
