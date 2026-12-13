import org.lwjgl.openal.AL;
import org.lwjgl.openal.AL10;
import org.lwjgl.openal.ALC;
import org.lwjgl.openal.ALC10;
import java.nio.ByteBuffer;
import java.nio.IntBuffer;

public final class AudioSmoke {
    public static void main(String[] args) {
        long device = ALC10.alcOpenDevice((ByteBuffer)null);
        if (device == 0) throw new IllegalStateException("OpenAL device");
        long context = ALC10.alcCreateContext(device, (IntBuffer)null);
        if (context == 0 || !ALC10.alcMakeContextCurrent(context))
            throw new IllegalStateException("OpenAL context");
        try {
            AL.createCapabilities(ALC.createCapabilities(device));
            int buffer = AL10.alGenBuffers();
            AL10.alBufferData(buffer, AL10.AL_FORMAT_MONO16, new short[480], 48000);
            if (AL10.alGetError() != AL10.AL_NO_ERROR) throw new IllegalStateException("OpenAL PCM");
            AL10.alDeleteBuffers(buffer);
            System.out.println("LWJGL_OPENAL_NULL_PASS");
        } finally {
            ALC10.alcMakeContextCurrent(0);
            ALC10.alcDestroyContext(context);
            ALC10.alcCloseDevice(device);
        }
    }
}
