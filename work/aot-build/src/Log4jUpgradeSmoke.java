import com.mojang.util.QueueLogAppender;
import java.util.concurrent.ArrayBlockingQueue;
import org.apache.logging.log4j.LogManager;
import org.apache.logging.log4j.core.impl.Log4jLogEvent;
import org.apache.logging.log4j.core.layout.PatternLayout;
import org.apache.logging.log4j.message.SimpleMessage;

/** Public library compatibility check. Does not create an account/session. */
public final class Log4jUpgradeSmoke {
    public static void main(String[] args) {
        String version = LogManager.class.getPackage().getImplementationVersion();
        if (!"2.26.1".equals(version)) throw new AssertionError("Wrong Log4j version");
        var queue = new ArrayBlockingQueue<String>(4);
        var appender = new QueueLogAppender("AotFixture", null,
            PatternLayout.newBuilder().withPattern("%m").build(), true, queue);
        appender.start();
        appender.append(Log4jLogEvent.newBuilder().setLoggerName("AotFixture")
            .setMessage(new SimpleMessage("public-fixture-message")).build());
        if (!"public-fixture-message".equals(queue.poll()))
            throw new AssertionError("Mojang queue appender compatibility");
        appender.stop();
        System.out.println("LOG4J_2261_MOJANG_APPENDER_PASS");
    }
}
