package brick.launch;

import java.lang.instrument.ClassFileTransformer;
import java.lang.instrument.Instrumentation;
import java.security.ProtectionDomain;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassVisitor;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.MethodVisitor;
import org.objectweb.asm.Opcodes;

public final class ExecAgent {
    public static void premain(String options, Instrumentation instrumentation) {
        instrumentation.addTransformer(new ClassFileTransformer() {
            @Override
            public byte[] transform(ClassLoader loader, String name, Class<?> type,
                                    ProtectionDomain domain, byte[] bytes) {
                if (!name.equals("io/github/headlesshq/headlessmc/java/launcher/ProcessBuilderImpl")) {
                    return null;
                }
                ClassReader reader = new ClassReader(bytes);
                ClassWriter writer = new ClassWriter(0);
                final int[] replaced = {0};
                reader.accept(new ClassVisitor(Opcodes.ASM9, writer) {
                    @Override
                    public MethodVisitor visitMethod(int access, String method, String descriptor,
                                                     String signature, String[] exceptions) {
                        MethodVisitor visitor = super.visitMethod(access, method, descriptor, signature, exceptions);
                        if (!method.equals("start")) return visitor;
                        return new MethodVisitor(Opcodes.ASM9, visitor) {
                            @Override
                            public void visitMethodInsn(int opcode, String owner, String target,
                                                        String desc, boolean isInterface) {
                                if (opcode == Opcodes.INVOKEVIRTUAL && owner.equals("java/lang/ProcessBuilder")
                                    && target.equals("start") && desc.equals("()Ljava/lang/Process;")) {
                                    super.visitMethodInsn(Opcodes.INVOKESTATIC, "brick/launch/ExecBridge", "start",
                                                          "(Ljava/lang/ProcessBuilder;)Ljava/lang/Process;", false);
                                    replaced[0]++;
                                } else {
                                    super.visitMethodInsn(opcode, owner, target, desc, isInterface);
                                }
                            }
                        };
                    }
                }, 0);
                if (replaced[0] != 1) throw new IllegalStateException("Unexpected launcher bytecode version");
                System.err.println("BRICK_EXEC_ADAPTER_READY");
                return writer.toByteArray();
            }
        });
    }
}
