package brick.tools;

import com.google.gson.*;
import java.nio.file.*;
import java.util.*;
import java.util.jar.*;
import org.objectweb.asm.*;

/** Audit only the mapped Mojang datafix namespace, from the pinned game JAR. */
public final class DfuInitAudit {
    public static void main(String[] args) throws Exception {
        JsonArray entries=new JsonParser().parse(Files.readString(Path.of(args[1]))).getAsJsonArray();
        List<String> hazards=new ArrayList<>(),fields=new ArrayList<>(),calls=new ArrayList<>();
        List<JarFile> jars=new ArrayList<>();
        Path source=Path.of(args[0]);
        if (Files.isDirectory(source)) {
            try (var paths=Files.list(source)) {
                for (Path path:paths.filter(p->p.toString().endsWith(".jar")).sorted().toList()) jars.add(new JarFile(path.toFile()));
            }
        } else jars.add(new JarFile(source.toFile()));
        try {
            for (JsonElement element : entries) {
                String name=element.getAsJsonObject().get("obfuscated").getAsString();
                JarEntry entry=null;JarFile jar=null;
                for (JarFile candidate:jars) {
                    entry=candidate.getJarEntry(name.replace('.','/')+".class");
                    if (entry!=null) { jar=candidate;break; }
                }
                if (entry==null) throw new IllegalStateException("Missing mapped class "+name);
                new ClassReader(jar.getInputStream(entry).readAllBytes()).accept(new ClassVisitor(Opcodes.ASM9) {
                    @Override public FieldVisitor visitField(int access,String field,String descriptor,String signature,Object value) {
                        if ((access & Opcodes.ACC_STATIC)!=0) {
                            fields.add(name+"."+field+" "+descriptor);
                            if (descriptor.matches(".*(java/(io|net|nio/file)/|java/lang/(Thread|Process)|java/util/(Random|SplittableRandom)).*"))
                                hazards.add("STATIC_FIELD "+name+"."+field+" "+descriptor);
                        }
                        return null;
                    }
                    @Override public MethodVisitor visitMethod(int access,String method,String descriptor,String signature,String[] exceptions) {
                        if (!method.equals("<clinit>")) return null;
                        return new MethodVisitor(Opcodes.ASM9) {
                            @Override public void visitMethodInsn(int opcode,String owner,String target,String desc,boolean itf) {
                                calls.add(name+" <clinit> -> "+owner+"."+target+desc);
                                if (owner.startsWith("java/net/") || owner.startsWith("java/nio/file/") ||
                                    owner.equals("java/lang/Thread") || owner.equals("java/lang/ProcessBuilder") ||
                                    owner.equals("java/util/Random") || owner.equals("java/util/SplittableRandom") ||
                                    owner.equals("java/lang/System") && Set.of("getenv","getProperty","currentTimeMillis","nanoTime").contains(target))
                                    hazards.add("STATIC_CALL "+name+" -> "+owner+"."+target);
                            }
                        };
                    }
                },ClassReader.SKIP_DEBUG|ClassReader.SKIP_FRAMES);
            }
        } finally { for (JarFile jar:jars) jar.close(); }
        Map<String,Object> report=new LinkedHashMap<>();report.put("classes",entries);report.put("static_fields",fields);
        report.put("static_initializer_calls",calls);report.put("hazards_requiring_review",hazards);
        Files.writeString(Path.of(args[2]),new GsonBuilder().setPrettyPrinting().create().toJson(report));
        System.out.println("MAPPED_DFU_INIT_AUDIT classes="+entries.size()+" hazards="+hazards.size());
        for (String hazard:hazards) System.out.println(hazard);
    }
}
