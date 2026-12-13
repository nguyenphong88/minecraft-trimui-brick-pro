package brick.nativegame;

import java.util.Random;

/** Keep the legacy villager converter's RNG per runtime, never bake its seed. */
public final class DfuRandomAccess {
    private DfuRandomAccess() { }
    public static Random get() { return RuntimeHolder.value; }
    public static void set(Random value) { RuntimeHolder.value=value; }
    static final class RuntimeHolder {
        static Random value=new Random();
    }
}
