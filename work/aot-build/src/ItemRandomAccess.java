package brick.nativegame;
import java.util.Random;
/** Item's distinct unseeded RNG remains fresh for each actual game process. */
public final class ItemRandomAccess {
    public static Random get(){return RuntimeHolder.value;}
    public static void set(Random value){RuntimeHolder.value=value;}
    static final class RuntimeHolder {static Random value=new Random();}
}
