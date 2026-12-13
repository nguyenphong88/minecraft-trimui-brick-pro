package brick.tools;
import java.io.*;
import java.lang.instrument.*;
import java.nio.charset.StandardCharsets;
import java.security.*;
import java.util.*;
/** Build/JVM-study only; operates after verification of the original signed JAR. */
public final class SpawnTransformAgent {
    private record Rule(String input,String output,int[][] edits) { }
    public static void premain(String options,Instrumentation instrumentation)throws Exception {
        if(options!=null&&!options.isEmpty())throw new IllegalArgumentException("Unexpected agent options");
        Map<String,Rule> rules=new HashMap<>();
        try(var stream=SpawnTransformAgent.class.getResourceAsStream("/spawn-patches.txt")) {
            if(stream==null)throw new IOException("Missing pinned spawn transform rules");
            for(String line:new String(stream.readAllBytes(),StandardCharsets.US_ASCII).split("\n")) {
                line=line.trim();
                if(line.isBlank())continue;
                String[] fields=line.split("\\|");
                String[] patches=fields[3].split(",");int[][] edits=new int[patches.length][3];
                for(int i=0;i<patches.length;i++)edits[i]=Arrays.stream(patches[i].split(":")).mapToInt(Integer::parseInt).toArray();
                if(rules.put(fields[0],new Rule(fields[1],fields[2],edits))!=null)throw new IOException("Duplicate transform");
            }
        }
        if(rules.size()!=2)throw new IOException("Expected exactly two pinned spawn classes");
        instrumentation.addTransformer(new ClassFileTransformer() {
            public byte[] transform(ClassLoader loader,String name,Class<?> redefined,ProtectionDomain domain,byte[] original) {
                Rule rule=rules.get(name);if(rule==null)return null;
                try {
                    if(redefined!=null||!hash(original).equals(rule.input()))throw new IllegalStateException("Unexpected game class");
                    var origin=domain==null?null:domain.getCodeSource();
                    if(origin==null||origin.getCertificates()==null||origin.getCertificates().length==0)
                        throw new IllegalStateException("Original game signer metadata missing");
                    byte[] modified=original.clone();
                    for(int[] edit:rule.edits()) {
                        if(edit.length!=3||(modified[edit[0]]&255)!=edit[1])throw new IllegalStateException("Unexpected original instruction");
                        modified[edit[0]]=(byte)edit[2];
                    }
                    if(!hash(modified).equals(rule.output()))throw new IllegalStateException("Unexpected transform output");
                    System.err.println("BRICK_SPAWN_TRANSFORM_APPLIED="+name+" ORIGINAL_SIGNERS_PRESENT=true EDITED_BYTES="+rule.edits().length);
                    return modified;
                } catch(Throwable failure) {
                    System.err.println("BRICK_SPAWN_TRANSFORM_REJECTED="+name);
                    Runtime.getRuntime().halt(91);return null;
                }
            }
        });
        System.err.println("BRICK_SPAWN_TRANSFORM_POLICY=ticket3,ticking25,full49");
    }
    private static String hash(byte[] bytes)throws NoSuchAlgorithmException {
        return HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(bytes));
    }
}
