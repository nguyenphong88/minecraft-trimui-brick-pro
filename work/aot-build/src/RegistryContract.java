package brick.nativegame;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.HexFormat;
/** Whole registry ID/order/content comparison against original bootstrap. */
public final class RegistryContract {
    private static void check(Object value,int expected,String hash)throws Exception {
        MessageDigest digest=MessageDigest.getInstance("SHA-256");int id=0;
        for(Object entry:(Iterable<?>)value) {
            if(entry==null)throw new AssertionError("Null registry entry");
            digest.update((id++ +"|"+entry+"\n").getBytes(StandardCharsets.UTF_8));
        }
        if(id!=expected || !HexFormat.of().formatHex(digest.digest()).equals(hash))
            throw new AssertionError("Original registry ID/content mismatch: "+id);
    }
    public static void verify()throws Exception {
        check(Class.forName("gm").getField("Q").get(null),763,"17e33cf58aea9bc49c40ccfbed391f9ac1d48e9efa04f5414787f2aea2ba0d37");
        check(Class.forName("gm").getField("T").get(null),976,"7884ec5f2a82aeb68acdb1331347c65f3555666a56bf1aa2c79f4eb212def725");
        check(Class.forName("buo").getField("m").get(null),17112,"cc841e127404cfb7bb26570f7f67a97592eeddaa61ae39152da63f847652d20b");
    }
}
