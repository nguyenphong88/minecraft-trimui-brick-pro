package brick.nativegame;

import io.netty.channel.ReflectiveChannelFactory;
import io.netty.channel.local.LocalChannel;
import io.netty.channel.local.LocalServerChannel;
import io.netty.channel.local.LocalAddress;
import io.netty.channel.*;
import io.netty.bootstrap.*;
import io.netty.buffer.*;
import io.netty.util.ResourceLeakDetector;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicReference;
import java.util.Arrays;

/** No socket, account or game session; actual factories used for local play. */
public final class NativeNettyContract {
    public static void main(String[] args) throws Exception {
        LocalServerChannel server=new ReflectiveChannelFactory<>(LocalServerChannel.class).newChannel();
        LocalChannel client=new ReflectiveChannelFactory<>(LocalChannel.class).newChannel();
        if (!server.isOpen() || !client.isOpen()) throw new AssertionError("Local channels not open");
        client.unsafe().closeForcibly();server.unsafe().closeForcibly();
        if (server.isOpen() || client.isOpen()) throw new AssertionError("Local channels not closed");
        System.out.println("NATIVE_NETTY_LOCAL_CHANNEL_FACTORIES_AND_CLOSE_PASS");
        // Contract process only: exercise exclusion metadata and direct buffers.
        ResourceLeakDetector.setLevel(ResourceLeakDetector.Level.PARANOID);
        byte[] payload={0x42,0x72,0x69,0x63,0x6b};
        CountDownLatch received=new CountDownLatch(1);
        AtomicReference<Throwable> failure=new AtomicReference<>();
        DefaultEventLoopGroup loops=new DefaultEventLoopGroup(2);
        Channel listener=null,connection=null;
        try {
            listener=new ServerBootstrap().group(loops).channel(LocalServerChannel.class)
                .childHandler(new ChannelInitializer<LocalChannel>() {
                    protected void initChannel(LocalChannel ch) {
                        ch.pipeline().addLast(new SimpleChannelInboundHandler<ByteBuf>() {
                            protected void channelRead0(ChannelHandlerContext ctx,ByteBuf msg) {
                                byte[] value=new byte[msg.readableBytes()];msg.getBytes(msg.readerIndex(),value);
                                if (!Arrays.equals(value,payload)) throw new AssertionError("Server payload mismatch");
                                ctx.writeAndFlush(msg.copy());
                            }
                            public void exceptionCaught(ChannelHandlerContext ctx,Throwable error) {
                                failure.set(error);received.countDown();ctx.close();
                            }
                        });
                    }
                }).bind(new LocalAddress("brick-native-contract")).sync().channel();
            connection=new Bootstrap().group(loops).channel(LocalChannel.class)
                .handler(new ChannelInitializer<LocalChannel>() {
                    protected void initChannel(LocalChannel ch) {
                        ch.pipeline().addLast(new SimpleChannelInboundHandler<ByteBuf>() {
                            protected void channelRead0(ChannelHandlerContext ctx,ByteBuf msg) {
                                byte[] value=new byte[msg.readableBytes()];msg.readBytes(value);
                                if (!Arrays.equals(value,payload)) failure.set(new AssertionError("Echo payload mismatch"));
                                received.countDown();
                            }
                            public void exceptionCaught(ChannelHandlerContext ctx,Throwable error) {
                                failure.set(error);received.countDown();ctx.close();
                            }
                        });
                    }
                }).connect(listener.localAddress()).sync().channel();
            connection.writeAndFlush(PooledByteBufAllocator.DEFAULT.directBuffer(payload.length).writeBytes(payload)).sync();
            if (!received.await(30,TimeUnit.SECONDS)) throw new AssertionError("Local echo timed out");
            if (failure.get()!=null) throw new AssertionError("Local echo failed",failure.get());
        } finally {
            if (connection!=null) connection.close().sync();
            if (listener!=null) listener.close().sync();
            loops.shutdownGracefully(0,5,TimeUnit.SECONDS).sync();
        }
        if (!loops.isTerminated()) throw new AssertionError("Event loops survived shutdown");
        System.out.println("NATIVE_NETTY_LOCAL_BIND_CONNECT_BUFFER_ECHO_SHUTDOWN_PASS");
    }
}
