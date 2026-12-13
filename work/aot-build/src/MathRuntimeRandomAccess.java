package brick.nativegame;

import java.util.Random;

/** Separate from the legacy datafix RNG, as in the original game. */
public final class MathRuntimeRandomAccess {
    private MathRuntimeRandomAccess() { }
    public static Random get() { return RuntimeHolder.value; }
    public static void set(Random value) { RuntimeHolder.value=value; }
    static final class RuntimeHolder {
        static Random value=new Random();
    }
}
