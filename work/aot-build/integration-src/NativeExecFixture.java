import io.github.headlesshq.headlessmc.java.launcher.ProcessBuilderImpl;

public final class NativeExecFixture {
    public static void main(String[] args) throws Exception {
        new ProcessBuilderImpl().start();
        throw new AssertionError("AOT transition did not replace the launcher JVM");
    }
}
