package brick.tools;
import java.io.*;
import java.lang.instrument.*;
import java.nio.charset.StandardCharsets;
import java.security.*;
import java.util.*;
/** Builder-only: preserve class/hash descriptions without application toString(). */
public final class BuilderDiagnosticsAgent {
    public static void premain(String options,Instrumentation instrumentation)throws Exception {
        String[] rule;
        try(var stream=BuilderDiagnosticsAgent.class.getResourceAsStream("/bounded-scanner-rule.txt")) {
            if(stream==null)throw new IOException("Missing pinned compiler diagnostic rule");
            rule=new String(stream.readAllBytes(),StandardCharsets.US_ASCII).trim().split("\\|");
        }
        if(rule.length!=3)throw new IOException("Invalid compiler diagnostic rule");
        int offset=Integer.parseInt(rule[2]);
        instrumentation.addTransformer(new ClassFileTransformer() {
            public byte[] transform(ClassLoader loader,String name,Class<?> redefined,ProtectionDomain domain,byte[] original) {
                if(!name.equals("com/oracle/graal/pointsto/ObjectScanner"))return null;
                try {
                    if(redefined!=null||!hash(original).equals(rule[0])||original[offset]!=4)
                        throw new IllegalStateException("Unexpected compiler class");
                    byte[] modified=original.clone();modified[offset]=3;
                    if(!hash(modified).equals(rule[1]))throw new IllegalStateException("Unexpected diagnostic patch");
                    System.err.println("BRICK_BOUNDED_BUILD_DIAGNOSTICS_APPLIED=ObjectScanner.asString:includeContents=false");
                    return modified;
                } catch(Throwable failure) {
                    System.err.println("BRICK_BOUNDED_BUILD_DIAGNOSTICS_REJECTED");
                    Runtime.getRuntime().halt(92);return null;
                }
            }
        });
    }
    private static String hash(byte[] bytes)throws NoSuchAlgorithmException {
        return HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(bytes));
    }
}
