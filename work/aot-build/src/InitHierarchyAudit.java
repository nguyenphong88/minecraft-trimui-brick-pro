package brick.tools;
import java.nio.file.*;
import java.util.*;
import java.util.jar.*;
import org.objectweb.asm.*;
import com.google.gson.*;
/** Conservative independent supertype-policy check using actual staged bytecode. */
public final class InitHierarchyAudit {
    public static void main(String[] args)throws Exception {
        Path input=Path.of(args[0]);Map<String,List<String>> parents=new HashMap<>();
        try(var files=Files.list(input.resolve("jars"))) {
            for(Path file:files.filter(p->p.toString().endsWith(".jar")).toList())try(JarFile jar=new JarFile(file.toFile())) {
                for(JarEntry entry:Collections.list(jar.entries())) {
                    if(!entry.getName().endsWith(".class")||entry.getName().startsWith("META-INF/"))continue;
                    ClassReader reader=new ClassReader(jar.getInputStream(entry).readAllBytes());
                    List<String> edges=new ArrayList<>();
                    if(reader.getSuperName()!=null)edges.add(reader.getSuperName().replace('/','.'));
                    for(String name:reader.getInterfaces())edges.add(name.replace('/','.'));
                    parents.putIfAbsent(reader.getClassName().replace('/','.'),edges);
                }
            }
        }
        List<String> build=new ArrayList<>(),runtime=new ArrayList<>();
        for(String line:Files.readAllLines(input.resolve("native-image.args"))) {
            if(line.startsWith("--initialize-at-build-time="))build.addAll(Arrays.asList(line.substring(line.indexOf('=')+1).split(",")));
            if(line.startsWith("--initialize-at-run-time="))runtime.addAll(Arrays.asList(line.substring(line.indexOf('=')+1).split(",")));
        }
        Map<String,Set<String>> conflicts=new TreeMap<>();int checked=0;
        for(String type:parents.keySet()) {
            if(build.stream().noneMatch(root->type.equals(root)||!parents.containsKey(root)&&type.startsWith(root+'.')))continue;
            checked++;Set<String> seen=new HashSet<>();Deque<String> todo=new ArrayDeque<>();todo.add(type);
            while(!todo.isEmpty()) {
                String ancestor=todo.remove();if(!seen.add(ancestor))continue;
                for(String root:runtime)if(ancestor.equals(root)||!parents.containsKey(root)&&ancestor.startsWith(root+'.'))
                    conflicts.computeIfAbsent(root,k->new TreeSet<>()).add(type);
                todo.addAll(parents.getOrDefault(ancestor,List.of()));
            }
        }
        Map<String,Object> proof=new LinkedHashMap<>();proof.put("scope","Conservative class/interface ancestor check; not native/hardware acceptance");
        proof.put("available_classes",parents.size());proof.put("build_types_checked",checked);proof.put("runtime_ancestor_conflicts",conflicts);
        Files.writeString(Path.of(args[1]),new GsonBuilder().setPrettyPrinting().create().toJson(proof));
        System.out.println("STAGED_INIT_HIERARCHY_AUDIT build_types="+checked+" conflict_root_count="+conflicts.size());
    }
}
