import org.lwjgl.glfw.GLFW;
import org.lwjgl.glfw.GLFWErrorCallback;
import org.lwjgl.opengl.GL;
import org.lwjgl.opengl.GL11;
import org.lwjgl.opengl.GL20;
import org.lwjgl.system.MemoryStack;
import java.nio.ByteBuffer;

public final class GraphicsSmoke {
    public static void main(String[] args) {
        final int[] errors = {0};
        GLFWErrorCallback callback = GLFWErrorCallback.create((error, description) -> errors[0]++).set();
        long window = 0;
        if (!GLFW.glfwInit()) throw new IllegalStateException("glfwInit");
        try {
            GLFW.glfwWindowHint(0x7fffffff, 0);
            if (errors[0] != 1) throw new IllegalStateException("Native callback did not reach Java");
            System.out.println("NATIVE_CALLBACK_PASS");
            GLFW.glfwDefaultWindowHints();
            GLFW.glfwWindowHint(GLFW.GLFW_CONTEXT_VERSION_MAJOR, 2);
            GLFW.glfwWindowHint(GLFW.GLFW_CONTEXT_VERSION_MINOR, 0);
            window = GLFW.glfwCreateWindow(320, 240, "ARM64 fixture", 0, 0);
            if (window == 0) throw new IllegalStateException("glfwCreateWindow");
            GLFW.glfwMakeContextCurrent(window);
            GL.createCapabilities();
            int shader = GL20.glCreateShader(GL20.GL_VERTEX_SHADER);
            GL20.glShaderSource(shader, "#version 120\nvoid main() { gl_Position=gl_Vertex; }");
            GL20.glCompileShader(shader);
            if (GL20.glGetShaderi(shader, GL20.GL_COMPILE_STATUS) == 0)
                throw new IllegalStateException(GL20.glGetShaderInfoLog(shader));
            GL20.glDeleteShader(shader);
            System.out.println("JAVA_DESKTOP_GL " + GL11.glGetString(GL11.GL_VERSION) +
                               " renderer=" + GL11.glGetString(GL11.GL_RENDERER));
            if (!GL.getCapabilities().GL_ARB_framebuffer_object && !GL.getCapabilities().GL_EXT_framebuffer_object)
                throw new IllegalStateException("No framebuffer extension");
            GL11.glClearColor(0.25f, 0.5f, 0.75f, 1.0f);
            GL11.glClear(GL11.GL_COLOR_BUFFER_BIT);
            try (MemoryStack stack = MemoryStack.stackPush()) {
                ByteBuffer pixel = stack.malloc(4);
                GL11.glReadPixels(12, 12, 1, 1, GL11.GL_RGBA, GL11.GL_UNSIGNED_BYTE, pixel);
                if (Math.abs((pixel.get(0)&255)-64)>2 || Math.abs((pixel.get(1)&255)-128)>2 ||
                    Math.abs((pixel.get(2)&255)-191)>2 || (pixel.get(3)&255)<253)
                    throw new IllegalStateException("Unexpected framebuffer pixel");
            }
            GLFW.glfwSwapBuffers(window);
            System.out.println("JAVA_GL_SHADER_PIXEL_PASS");
        } finally {
            if (window != 0) {
                GL.setCapabilities(null);
                if (args.length != 0) GL.destroy();
                GLFW.glfwDestroyWindow(window);
            }
            GLFW.glfwSetErrorCallback(null);
            GLFW.glfwTerminate();
            callback.free();
        }
        System.out.println("JAVA_GL_CLEANUP_DONE");
    }
}
