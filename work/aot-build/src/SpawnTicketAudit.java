package brick.tools;
import java.nio.file.*;
import java.util.*;
import java.util.jar.*;
import org.objectweb.asm.*;
import com.google.gson.*;
/** Independent whole-JAR reference audit for the vanilla START ticket. */
public final class SpawnTicketAudit {
    public static void main(String[] args)throws Exception {
        List<String> references=new ArrayList<>();
        try(JarFile jar=new JarFile(args[0])) {
            for(JarEntry entry:Collections.list(jar.entries())) {
                if(!entry.getName().endsWith(".class"))continue;
                new ClassReader(jar.getInputStream(entry).readAllBytes()).accept(new ClassVisitor(Opcodes.ASM9) {
                    public MethodVisitor visitMethod(int access,String name,String desc,String signature,String[] exceptions) {
                        return new MethodVisitor(Opcodes.ASM9) {
                            public void visitFieldInsn(int opcode,String owner,String field,String type) {
                                if(opcode==Opcodes.GETSTATIC&&owner.equals("aal")&&field.equals("a")&&type.equals("Laal;"))
                                    references.add(entry.getName()+"::"+name+desc);
                            }
                        };
                    }
                },ClassReader.SKIP_DEBUG|ClassReader.SKIP_FRAMES);
            }
        }
        Files.writeString(Path.of(args[1]),new GsonBuilder().setPrettyPrinting().create().toJson(references));
        System.out.println("VANILLA_START_TICKET_REFERENCE_AUDIT references="+references.size());
    }
}
