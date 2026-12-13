import org.lwjgl.Version;
import org.lwjgl.glfw.GLFW;
import org.lwjgl.glfw.GLFWErrorCallback;

public final class NativeSmoke {
    public static void main(String[] args) {
        System.out.println("JAVA_ABI " + System.getProperty("java.version")
                + " " + System.getProperty("os.arch"));
        System.out.println("LWJGL " + Version.getVersion());
        GLFWErrorCallback error = GLFWErrorCallback.createPrint(System.err).set();
        try {
            if (!GLFW.glfwInit()) {
                System.out.println("GLFW_INIT_BLOCKED");
                System.exit(3);
            }
            System.out.println("GLFW_INIT_OK");
            GLFW.glfwTerminate();
        } finally {
            error.free();
        }
    }
}
