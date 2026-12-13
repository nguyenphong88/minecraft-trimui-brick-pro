package brick.tools;
import brick.nativegame.PreparedBootstrap;
import brick.nativegame.RegistryContract;
public final class PreparedBootstrapHostContract {
    public static void main(String[] args)throws Exception {
        var out=System.out;var err=System.err;
        if(!PreparedBootstrap.READY)throw new AssertionError("No prepared bootstrap");
        if(System.out!=out||System.err!=err)throw new AssertionError("Build stream escaped bootstrap");
        RegistryContract.verify();Class.forName("vm").getMethod("a").invoke(null);
        if(System.out!=out||System.err!=err)throw new AssertionError("Repeated bootstrap wrapped build streams");
        System.out.println("PREPARED_BOOTSTRAP_HOST_ID_CONTENT_AND_STREAM_RESTORE_PASS");
    }
}
