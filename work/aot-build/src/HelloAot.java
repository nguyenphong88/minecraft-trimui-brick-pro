public final class HelloAot {
    public static void main(String[] args) {
        String runtime = System.getProperty("org.graalvm.nativeimage.imagecode");
        if (!"runtime".equals(runtime)) throw new AssertionError("Not an AOT executable");
        System.out.println("NATIVE_HELLO_PASS arch=" + System.getProperty("os.arch")
            + " vm=" + System.getProperty("java.vm.name"));
    }
}
