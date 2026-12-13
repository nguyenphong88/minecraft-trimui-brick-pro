package brick.tools;
public class QuadApiHostProbe {public static void main(String[] args)throws Exception {
 Class<?> q=Class.forName("eba"),direction=Class.forName("gc"),sprite=Class.forName("ekc");Object north=direction.getEnumConstants()[2];int[] bytes=new int[32];
 Object instance=q.getConstructor(int[].class,int.class,direction,sprite,boolean.class).newInstance(bytes,7,north,null,true);
 var f=q.getDeclaredField("d");f.setAccessible(true);
 if(f.get(instance)!=null||q.getMethod("b").invoke(instance)!=bytes||!q.getMethod("d").invoke(instance).equals(7)||q.getMethod("e").invoke(instance)!=north||!q.getMethod("f").invoke(instance).equals(true))throw new AssertionError();
 System.out.println("ORIGINAL_QUAD_CONSTRUCTOR_GETTERS_AND_PROTECTED_SPRITE_FIELD_PASS");}}
