public final class RuntimeSmoke {
    public static void main(String[] args) {
        byte[] data = new byte[1024 * 1024];
        for (int i = 0; i < 100; i++) data[i] = (byte) i;
        System.out.println("JVM_PROGRAM_OK " + System.getProperty("java.version") + " "
                + System.getProperty("os.arch") + " heap=" + Runtime.getRuntime().maxMemory()
                + " threads=" + Runtime.getRuntime().availableProcessors() + " check=" + data[99]);
    }
}
