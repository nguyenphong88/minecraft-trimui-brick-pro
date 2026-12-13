package brick.tools;
import java.nio.file.*;
import java.util.*;
import java.util.jar.*;
import org.objectweb.asm.*;
import com.google.gson.*;
public final class BakedQuadAudit {
    public static void main(String[] args)throws Exception {
        List<String> subclasses=new ArrayList<>(),writes=new ArrayList<>();
        List<Map<String,Object>> callers=new ArrayList<>();
        try(JarFile jar=new JarFile(args[0])) {
            for(JarEntry entry:Collections.list(jar.entries())) {
                if(!entry.getName().endsWith(".class"))continue;
                new ClassReader(jar.getInputStream(entry).readAllBytes()).accept(new ClassVisitor(Opcodes.ASM9) {
                    public void visit(int v,int access,String name,String sig,String parent,String[] interfaces) {
                        if("eba".equals(parent))subclasses.add(name);
                    }
                    public MethodVisitor visitMethod(int access,String name,String desc,String sig,String[] exceptions) {
                        return new MethodVisitor(Opcodes.ASM9) {
                            boolean reads,stores;List<String> copying=new ArrayList<>();
                            String site=entry.getName()+"::"+name+desc;
                            public void visitInsn(int opcode){if(opcode==Opcodes.IASTORE)stores=true;}
                            public void visitFieldInsn(int opcode,String owner,String field,String type) {
                                if(owner.equals("eba")&&field.equals("a")&&opcode==Opcodes.PUTFIELD)writes.add(site);
                            }
                            public void visitMethodInsn(int op,String owner,String method,String type,boolean itf) {
                                if(owner.equals("eba")&&method.equals("b")&&type.equals("()[I"))reads=true;
                                if(owner.equals("java/util/Arrays")||owner.equals("java/lang/System")&&method.equals("arraycopy"))copying.add(owner+"."+method+type);
                            }
                            public void visitEnd(){if(reads)callers.add(Map.of("callsite",site,"int_array_store_in_method",stores,"array_calls",copying));}
                        };
                    }
                },ClassReader.SKIP_DEBUG|ClassReader.SKIP_FRAMES);
            }
        }
        Files.writeString(Path.of(args[1]),new GsonBuilder().setPrettyPrinting().create().toJson(Map.of("subclasses",subclasses,"vertices_field_writes",writes,"get_vertices_callers",callers)));
        System.out.println("PINNED_QUAD_BYTECODE_AUDIT subclasses="+subclasses.size()+" field_writes="+writes.size()+" getter_callers="+callers.size());
    }
}
