package brick.tools;
public final class SpawnAgentHostContract {
    public static void main(String[] args)throws Exception {
        for(String name:new String[]{"net.minecraft.server.MinecraftServer","aag"}) {
            Class<?> type=Class.forName(name,false,SpawnAgentHostContract.class.getClassLoader());
            var source=type.getProtectionDomain().getCodeSource();
            if(source==null||!source.getLocation().toString().endsWith("/1.16.5.jar")||source.getCertificates()==null||source.getCertificates().length==0)
                throw new AssertionError("Original signed game origin missing");
        }
        System.out.println("SPAWN_AGENT_ORIGINAL_SIGNED_JAR_AND_BOTH_CLASS_LOADS_PASS");
    }
}
