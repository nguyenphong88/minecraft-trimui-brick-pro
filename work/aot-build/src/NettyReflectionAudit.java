package brick.tools;
import java.nio.file.*;
import java.util.*;
import java.util.jar.*;
import org.objectweb.asm.*;
import com.google.gson.*;

/** Audit the exact pinned bytecode; no game or network session. */
public final class NettyReflectionAudit {
    public static void main(String[] args) throws Exception {
        List<Map<String,String>> exclusions=new ArrayList<>(),reflection=new ArrayList<>();
        try (JarFile jar=new JarFile(args[0])) {
            for (JarEntry entry:Collections.list(jar.entries())) {
                if (!entry.getName().endsWith(".class")) continue;
                new ClassReader(jar.getInputStream(entry).readAllBytes()).accept(new ClassVisitor(Opcodes.ASM9) {
                    public MethodVisitor visitMethod(int access,String name,String desc,String signature,String[] exceptions) {
                        return new MethodVisitor(Opcodes.ASM9) {
                            String lastType;
                            public void visitLdcInsn(Object value) {
                                if (value instanceof Type type) lastType=type.getClassName();
                            }
                            public void visitMethodInsn(int opcode,String owner,String method,String descriptor,boolean itf) {
                                String site=entry.getName()+"::"+name+desc;
                                if (owner.equals("io/netty/util/ResourceLeakDetector") && method.equals("addExclusions")) {
                                    if (lastType==null) throw new IllegalStateException("Dynamic exclusion target: "+site);
                                    exclusions.add(Map.of("class",lastType,"callsite",site));
                                }
                                if (owner.equals("java/lang/Class") && (method.startsWith("getDeclared")||method.startsWith("getConstructor")||method.startsWith("getMethod")||method.equals("forName")))
                                    reflection.add(Map.of("callsite",site,"call",method+descriptor,"last_literal_type",String.valueOf(lastType)));
                            }
                        };
                    }
                },ClassReader.SKIP_DEBUG|ClassReader.SKIP_FRAMES);
            }
        }
        Files.writeString(Path.of(args[1]),new GsonBuilder().setPrettyPrinting().create().toJson(Map.of("leak_exclusion_calls",exclusions,"reflection_calls",reflection)));
        System.out.println("PINNED_NETTY_AUDIT_EXCLUSIONS="+exclusions.size()+" REFLECTION_CALLS="+reflection.size());
    }
}
