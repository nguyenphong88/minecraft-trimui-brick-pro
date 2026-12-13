package brick.tools;
import brick.nativegame.VertexDataInterner;
import java.lang.ref.WeakReference;
import java.util.*;
import java.util.concurrent.*;
public final class VertexInternerHostContract {
    static WeakReference<int[]> temporary(){return new WeakReference<>(VertexDataInterner.intern(new int[]{729381,182736,987123}));}
    public static void main(String[] args)throws Exception {
        int[] original=new int[32];for(int i=0;i<original.length;i++)original[i]=17*i+3;
        int[] canonical=VertexDataInterner.intern(original),copy=original.clone();
        if(VertexDataInterner.intern(copy)!=canonical||!Arrays.equals(original,copy))throw new AssertionError("Changed vertex bytes");
        int[] a=new int[32],b=new int[32];a[1]=31;b[0]=1;
        if(Arrays.hashCode(a)!=Arrays.hashCode(b))throw new AssertionError("Collision fixture wrong");
        if(VertexDataInterner.intern(a)==VertexDataInterner.intern(b))throw new AssertionError("Hash collision merged distinct vertices");
        ExecutorService workers=Executors.newFixedThreadPool(4);
        try {
            List<Future<?>> futures=new ArrayList<>();
            for(int worker=0;worker<4;worker++)futures.add(workers.submit(()->{
                for(int i=0;i<5000;i++)if(VertexDataInterner.intern(copy.clone())!=canonical)throw new AssertionError("Concurrent canonicalization changed");
            }));
            for(Future<?> f:futures)f.get();
        } finally{workers.shutdown();if(!workers.awaitTermination(5,TimeUnit.SECONDS))throw new AssertionError("Worker leaked");}
        WeakReference<int[]> weak=temporary();
        for(int i=0;i<12&&weak.get()!=null;i++){System.gc();Thread.sleep(30);}
        if(weak.get()!=null)throw new AssertionError("Interner retained dead model payload");
        VertexDataInterner.intern(new int[]{1,2,3});
        System.out.println("VERTEX_INTERN_BYTES_COLLISION_CONCURRENCY_WEAK_LIFETIME_PASS");
    }
}
