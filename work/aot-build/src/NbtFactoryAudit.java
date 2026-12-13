package brick.tools;
import com.google.gson.*;
import org.objectweb.asm.*;
import java.nio.file.*;
import java.util.*;
import java.util.jar.*;
/** Select actual direct TagType implementations; never instantiate game classes. */
public final class NbtFactoryAudit {
 public static void main(String[] args)throws Exception {
  List<Map<String,Object>> selected=new ArrayList<>(),excluded=new ArrayList<>();
  try(JarFile jar=new JarFile(args[0])){
   for(JarEntry entry:Collections.list(jar.entries())){
    if(!entry.getName().endsWith(".class"))continue;
    ClassReader reader=new ClassReader(jar.getInputStream(entry).readAllBytes());
    if(!Arrays.asList(reader.getInterfaces()).contains("mv"))continue;
    List<String> fields=new ArrayList<>(),clinits=new ArrayList<>(),constructors=new ArrayList<>();
    reader.accept(new ClassVisitor(Opcodes.ASM9){
     public FieldVisitor visitField(int access,String name,String descriptor,String signature,Object value){fields.add(access+" "+name+" "+descriptor);return null;}
     public MethodVisitor visitMethod(int access,String name,String descriptor,String signature,String[] exceptions){
      if(name.equals("<clinit>"))clinits.add(descriptor);
      if(!name.equals("<init>"))return null;
      constructors.add("DESCRIPTOR "+descriptor);
      return new MethodVisitor(Opcodes.ASM9){public void visitMethodInsn(int opcode,String owner,String target,String desc,boolean itf){constructors.add(owner+"."+target+desc);}};
     }
    },ClassReader.SKIP_DEBUG|ClassReader.SKIP_FRAMES);
    Map<String,Object> record=new LinkedHashMap<>();record.put("obfuscated",reader.getClassName().replace('/','.'));record.put("official","TagType implementation from actual bytecode");record.put("fields",fields);record.put("class_initializers",clinits);record.put("constructor_calls",constructors);
    if(fields.isEmpty()&&clinits.isEmpty()&&constructors.equals(List.of("DESCRIPTOR ()V","java/lang/Object.<init>()V")))selected.add(record);else excluded.add(record);
   }
  }
  selected.sort(Comparator.comparing(x->(String)x.get("obfuscated")));excluded.sort(Comparator.comparing(x->(String)x.get("obfuscated")));
  Map<String,Object> proof=new LinkedHashMap<>();proof.put("scope","Actual original1.16.5 bytecode; stateless TagType factories only; no class execution");proof.put("selected",selected);proof.put("excluded_stateful",excluded);
  Files.writeString(Path.of(args[1]),new GsonBuilder().setPrettyPrinting().create().toJson(proof));
  System.out.println("NBT_FACTORY_BYTECODE_AUDIT selected="+selected.size()+" excluded="+excluded.size());
 }
}
