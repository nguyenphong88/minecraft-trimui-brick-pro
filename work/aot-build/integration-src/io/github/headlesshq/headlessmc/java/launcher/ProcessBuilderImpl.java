package io.github.headlesshq.headlessmc.java.launcher;

public final class ProcessBuilderImpl {
    public Process start() throws Exception {
        java.nio.file.Files.writeString(java.nio.file.Path.of("/tmp/before.pid"), Long.toString(ProcessHandle.current().pid()));
        ProcessBuilder builder = new ProcessBuilder("/app/runtime/java8/bin/java", "-Xms48m", "-Xmx288m",
            "-XX:+UseSerialGC", "-XX:ActiveProcessorCount=2", "-XX:ReservedCodeCacheSize=32m",
            "-Djava.library.path=/wrong-old-natives", "-Dorg.lwjgl.glfw.libname=/app/bin/libbrickglfw.so",
            "-Dorg.lwjgl.opengl.libname=/app/bin/libbrickGL.so", "-cp", "/unused-classpath.jar",
            "net.minecraft.client.main.Main", "destroy");
        builder.inheritIO();
        return builder.start();
    }
}
