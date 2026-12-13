public final class AotGraphics {
    public static void main(String[] args) {
        if (!"runtime".equals(System.getProperty("org.graalvm.nativeimage.imagecode")))
            throw new AssertionError("Not an AOT executable");
        GraphicsSmoke.main(args);
        AudioSmoke.main(new String[0]);
        System.out.println("NATIVE_GRAPHICS_AUDIO_PASS");
    }
}
