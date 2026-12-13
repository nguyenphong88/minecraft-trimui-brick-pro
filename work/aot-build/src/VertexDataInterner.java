package brick.nativegame;
import java.lang.ref.*;
import java.nio.file.*;
import java.util.*;
/** Share immutable vanilla quad payloads; weak values permit resource reload GC. */
public final class VertexDataInterner {
    private static final ReferenceQueue<int[]> queue=new ReferenceQueue<>();
    private static final Map<Integer,List<Entry>> buckets=new HashMap<>();
    private static long calls,created,sharedBytes;
    private static final class Entry extends WeakReference<int[]> {
        final int hash;
        Entry(int[] value,int hash){super(value,queue);this.hash=hash;}
    }
    public static synchronized int[] intern(int[] value) {
        calls++;
        if(value==null)return null;
        Entry dead;
        while((dead=(Entry)queue.poll())!=null) {
            List<Entry> entries=buckets.get(dead.hash);
            if(entries!=null){entries.remove(dead);if(entries.isEmpty())buckets.remove(dead.hash);}
        }
        int hash=Arrays.hashCode(value);
        List<Entry> entries=buckets.computeIfAbsent(hash,key->new ArrayList<>());
        for(Entry entry:entries) {
            int[] existing=entry.get();
            if(existing==value)return existing;
            if(existing!=null && Arrays.equals(existing,value)){sharedBytes+=(long)value.length*4;return existing;}
        }
        entries.add(new Entry(value,hash));created++;return value;
    }
    public static synchronized String summary() {
        return "VertexDedupCalls="+calls+" UniqueArraysCreated="+created+" SharedVertexPayloadBytes="+sharedBytes+"\n";
    }
    public static void report() {
        String metric=System.getenv("BRICK_METRICS");
        if(metric==null)return;
        try{Files.writeString(Path.of(metric),summary(),StandardOpenOption.CREATE,StandardOpenOption.APPEND);}
        catch(Exception ignored){/* Optional numeric performance telemetry only. */}
    }
}
