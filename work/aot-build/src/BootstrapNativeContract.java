package brick.nativegame;
import java.util.Arrays;
public final class BootstrapNativeContract {
    static Object spriteValue(Class<?> quad,Object value)throws Exception {var field=quad.getDeclaredField("d");field.setAccessible(true);return field.get(value);}
    public static void main(String[] args)throws Exception {
        if(!PreparedBootstrap.READY)throw new AssertionError("Bootstrap not prepared");
        var flag=Class.forName("vm").getDeclaredField("b");flag.setAccessible(true);
        if(!flag.getBoolean(null))throw new AssertionError("Original bootstrap flag missing");
        RegistryContract.verify();
        if(BootstrapStdoutAccess.get()!=System.out)throw new AssertionError("Frozen build stdout");
        if(ItemRandomAccess.get()==MathRuntimeRandomAccess.get()||ItemRandomAccess.get()==DfuRandomAccess.get())
            throw new AssertionError("Item RNG must be separate");
        ClassLoader loader=BootstrapNativeContract.class.getClassLoader();
        Class<?> quad=Class.forName("eba",false,loader),direction=Class.forName("gc",false,loader),sprite=Class.forName("ekc",false,loader);
        Object north=direction.getEnumConstants()[2];
        var ctor=quad.getConstructor(int[].class,int.class,direction,sprite,boolean.class);
        int[] first=new int[32];for(int i=0;i<first.length;i++)first[i]=i*31+7;
        Object a=ctor.newInstance(first,7,north,null,true),b=ctor.newInstance(first.clone(),7,north,null,true);
        int[] av=(int[])quad.getMethod("b").invoke(a),bv=(int[])quad.getMethod("b").invoke(b);
        if(av!=bv||!Arrays.equals(av,first))throw new AssertionError("Quad payload not shared faithfully");
        if(!quad.getMethod("d").invoke(a).equals(7)||quad.getMethod("e").invoke(a)!=north||!quad.getMethod("f").invoke(a).equals(true)||spriteValue(quad,a)!=null)
            throw new AssertionError("Original quad fields changed");
        System.out.println("ORIGINAL_BOOTSTRAP_REGISTRY_ID_CONTENT_AND_RUNTIME_STREAM_RNG_PASS");
        System.out.println("NATIVE_QUAD_VERTEX_IDENTITY_BYTES_AND_ALL_FIELDS_PASS");
    }
}
