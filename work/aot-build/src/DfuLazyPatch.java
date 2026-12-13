package brick.tools;

import java.nio.file.Files;
import java.nio.file.Path;
import java.security.MessageDigest;
import java.util.HexFormat;
import java.util.jar.JarEntry;
import java.util.jar.JarFile;
import java.util.jar.JarOutputStream;
import org.objectweb.asm.*;

/** Experimental, exact-version dependency transform. Not applied to baseline r2.
 * Keeps the complete schema/fixer/version sets; omits speculative precache tasks.
 * Actual migration continues through DataFixerUpper.update/getRule unchanged.
 */
public final class DfuLazyPatch {
    public static void main(String[] args) throws Exception {
        Path source=Path.of(args[0]), destination=Path.of(args[1]);
        if (Files.exists(destination)) throw new IllegalStateException("Refusing to overwrite dependency");
        String inputHash=HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(Files.readAllBytes(source)));
        if (!inputHash.equals("58fcc65cf4bde25a70073e574a15cff790df176920dd219291d5649f24417316"))
            throw new IllegalStateException("Only the verified Mojang DataFixerUpper 4.0.26 input is supported");
        String target="com/mojang/datafixers/DataFixerBuilder.class";
        try (JarFile jar=new JarFile(source.toFile())) {
            for (var entries=jar.entries(); entries.hasMoreElements();) {
                String name=entries.nextElement().getName();
                if (name.matches("META-INF/.*\\.(SF|RSA|DSA|EC)"))
                    throw new IllegalStateException("Signed dependency: rebuild from source instead");
            }
            byte[] original=jar.getInputStream(jar.getJarEntry(target)).readAllBytes();
            if (((original[6]&255)<<8|(original[7]&255))!=52) throw new IllegalStateException("Wrong class version");
            ClassReader reader=new ClassReader(original);
            ClassWriter writer=new ClassWriter(reader,0);
            int[] matches={0};
            reader.accept(new ClassVisitor(Opcodes.ASM9,writer) {
                @Override public MethodVisitor visitMethod(int access,String name,String descriptor,String signature,String[] exceptions) {
                    MethodVisitor mv=super.visitMethod(access,name,descriptor,signature,exceptions);
                    if (!name.equals("build") || !descriptor.equals("(Ljava/util/concurrent/Executor;)Lcom/mojang/datafixers/DataFixer;")) return mv;
                    matches[0]++;
                    String owner="com/mojang/datafixers/DataFixerBuilder";
                    String upper="com/mojang/datafixers/DataFixerUpper";
                    String map="it/unimi/dsi/fastutil/ints/Int2ObjectAVLTreeMap";
                    String set="it/unimi/dsi/fastutil/ints/IntAVLTreeSet";
                    mv.visitCode();
                    mv.visitTypeInsn(Opcodes.NEW,upper);mv.visitInsn(Opcodes.DUP);
                    mv.visitTypeInsn(Opcodes.NEW,map);mv.visitInsn(Opcodes.DUP);mv.visitVarInsn(Opcodes.ALOAD,0);
                    mv.visitFieldInsn(Opcodes.GETFIELD,owner,"schemas","Lit/unimi/dsi/fastutil/ints/Int2ObjectSortedMap;");
                    mv.visitMethodInsn(Opcodes.INVOKESPECIAL,map,"<init>","(Lit/unimi/dsi/fastutil/ints/Int2ObjectSortedMap;)V",false);
                    mv.visitTypeInsn(Opcodes.NEW,"java/util/ArrayList");mv.visitInsn(Opcodes.DUP);mv.visitVarInsn(Opcodes.ALOAD,0);
                    mv.visitFieldInsn(Opcodes.GETFIELD,owner,"globalList","Ljava/util/List;");
                    mv.visitMethodInsn(Opcodes.INVOKESPECIAL,"java/util/ArrayList","<init>","(Ljava/util/Collection;)V",false);
                    mv.visitTypeInsn(Opcodes.NEW,set);mv.visitInsn(Opcodes.DUP);mv.visitVarInsn(Opcodes.ALOAD,0);
                    mv.visitFieldInsn(Opcodes.GETFIELD,owner,"fixerVersions","Lit/unimi/dsi/fastutil/ints/IntSortedSet;");
                    mv.visitMethodInsn(Opcodes.INVOKESPECIAL,set,"<init>","(Lit/unimi/dsi/fastutil/ints/IntSortedSet;)V",false);
                    mv.visitMethodInsn(Opcodes.INVOKESPECIAL,upper,"<init>","(Lit/unimi/dsi/fastutil/ints/Int2ObjectSortedMap;Ljava/util/List;Lit/unimi/dsi/fastutil/ints/IntSortedSet;)V",false);
                    mv.visitInsn(Opcodes.ARETURN);mv.visitMaxs(7,2);mv.visitEnd();
                    return null;
                }
            },0);
            if (matches[0]!=1) throw new IllegalStateException("Unexpected dependency method layout");
            try (JarOutputStream output=new JarOutputStream(Files.newOutputStream(destination))) {
                for (var entries=jar.entries();entries.hasMoreElements();) {
                    JarEntry entry=entries.nextElement();output.putNextEntry(new JarEntry(entry.getName()));
                    if (!entry.isDirectory()) output.write(entry.getName().equals(target)?writer.toByteArray():jar.getInputStream(entry).readAllBytes());
                    output.closeEntry();
                }
            }
        }
        System.out.println("DFU_LAZY_DEPENDENCY_COPY_CREATED");
    }
}
