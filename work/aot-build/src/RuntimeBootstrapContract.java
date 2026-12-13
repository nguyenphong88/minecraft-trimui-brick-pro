package brick.nativegame;
import java.util.Arrays;
public final class RuntimeBootstrapContract {
    static Object spriteValue(Class<?> quad,Object value)throws Exception {var field=quad.getDeclaredField("d");field.setAccessible(true);return field.get(value);}
    public static void main(String[] args)throws Exception {
        var stdout=System.out;
        Class<?> bootstrap=Class.forName("vm");
        bootstrap.getMethod("a").invoke(null);
        RegistryContract.verify();
        var flag=bootstrap.getDeclaredField("b");flag.setAccessible(true);
        var output=bootstrap.getDeclaredField("a");output.setAccessible(true);
        if(!flag.getBoolean(null)||output.get(null)!=stdout)throw new AssertionError("Original runtime bootstrap/stream missing");
        var itemField=Class.forName("blx").getDeclaredField("h");itemField.setAccessible(true);
        Object itemRandom=itemField.get(null);
        if(itemRandom==DfuRandomAccess.get()||itemRandom==MathRuntimeRandomAccess.get())throw new AssertionError("Item RNG shared with DFU/math");
        ClassLoader loader=RuntimeBootstrapContract.class.getClassLoader();
        Class<?> quad=Class.forName("eba",false,loader),direction=Class.forName("gc",false,loader),sprite=Class.forName("ekc",false,loader);
        Object north=direction.getEnumConstants()[2];
        var ctor=quad.getConstructor(int[].class,int.class,direction,sprite,boolean.class);
        int[] first=new int[32];for(int i=0;i<first.length;i++)first[i]=i*31+7;
        Object a=ctor.newInstance(first,7,north,null,true),b=ctor.newInstance(first.clone(),7,north,null,true);
        int[] av=(int[])quad.getMethod("b").invoke(a),bv=(int[])quad.getMethod("b").invoke(b);
        if(av!=bv||!Arrays.equals(av,first))throw new AssertionError("Quad payload sharing changed bytes");
        if(!quad.getMethod("d").invoke(a).equals(7)||quad.getMethod("e").invoke(a)!=north||!quad.getMethod("f").invoke(a).equals(true)||spriteValue(quad,a)!=null)
            throw new AssertionError("Original quad fields changed");
        System.out.println("ORIGINAL_RUNTIME_BOOTSTRAP_REGISTRY_ID_CONTENT_STREAM_RNG_PASS");
        System.out.println("NATIVE_QUAD_VERTEX_IDENTITY_BYTES_AND_ALL_FIELDS_PASS");
    }
}
