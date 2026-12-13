package brick.nativegame;

import com.google.gson.Gson;
import com.mojang.authlib.yggdrasil.response.PrivilegesResponse;
import com.mojang.authlib.yggdrasil.response.Response;

/** Synthetic JSON only. Does not authenticate, grant ownership or contact servers. */
public final class AuthlibJsonContract {
    public static void main(String[] args) {
        Gson gson=new Gson();
        for (boolean enabled : new boolean[]{false,true}) {
            String flag=Boolean.toString(enabled);
            String json="{\"privileges\":{\"onlineChat\":{\"enabled\":"+flag+"},"
                +"\"multiplayerServer\":{\"enabled\":"+flag+"},\"multiplayerRealms\":{\"enabled\":"+flag+"}}}";
            PrivilegesResponse response=gson.fromJson(json,PrivilegesResponse.class);
            var privileges=response.getPrivileges();
            if (privileges==null || privileges.getOnlineChat().isEnabled()!=enabled
                || privileges.getMultiplayerServer().isEnabled()!=enabled
                || privileges.getMultiplayerRealms().isEnabled()!=enabled)
                throw new AssertionError("Official response model did not preserve the supplied flags");
        }
        Response denied=gson.fromJson("{\"error\":\"FixtureError\",\"errorMessage\":\"fixture-only\",\"cause\":\"fixture\"}",Response.class);
        if (!"FixtureError".equals(denied.getError()) || !"fixture-only".equals(denied.getErrorMessage()))
            throw new AssertionError("Error response lost");
        System.out.println("AUTHLIB_SYNTHETIC_JSON_FLAGS_AND_ERROR_PASS");
    }
}
