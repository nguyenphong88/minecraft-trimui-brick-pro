package brick.tools;
import io.netty.buffer.*;
/** Host-side check of the exact pinned allocator property semantics. */
public final class NettyPoolBudgetContract {
    public static void main(String[] args) {
        PooledByteBufAllocator allocator=PooledByteBufAllocator.DEFAULT;
        PooledByteBufAllocatorMetric metric=allocator.metric();
        if (metric.numHeapArenas()!=1 || metric.numDirectArenas()!=1 || metric.chunkSize()!=1048576)
            throw new AssertionError("Unexpected arena/chunk policy: "+metric);
        for (boolean direct:new boolean[]{false,true}) {
            for (int size:new int[]{1,8193,1048576,3145728}) {
                ByteBuf b=direct?allocator.directBuffer(size):allocator.heapBuffer(size);
                try {
                    b.setByte(0,0x42);b.setByte(size-1,0x31);
                    if (b.getByte(size-1)!=0x31 || size>1 && b.getByte(0)!=0x42)
                        throw new AssertionError("Buffer contents changed");
                } finally { if (!b.release() || b.refCnt()!=0) throw new AssertionError("Buffer not released"); }
            }
        }
        System.out.println("PINNED_NETTY_ONE_ARENA_1MIB_CHUNK_AND_OVERSIZED_BUFFER_RELEASE_PASS");
    }
}
