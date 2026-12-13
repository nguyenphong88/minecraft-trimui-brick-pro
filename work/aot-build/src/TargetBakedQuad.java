package brick.nativegame;
import com.oracle.svm.core.annotate.*;
@TargetClass(className="gc") final class TargetQuadDirection { }
@TargetClass(className="ekc") final class TargetQuadSprite { }
@TargetClass(className="eba")
final class TargetBakedQuad {
    @Alias protected int[] a;
    @Alias protected int b;
    @Alias protected TargetQuadDirection c;
    @Alias protected TargetQuadSprite d;
    @Alias private boolean e;
    @Substitute
    public TargetBakedQuad(int[] vertices,int tint,TargetQuadDirection direction,TargetQuadSprite sprite,boolean shade) {
        a=VertexDataInterner.intern(vertices);b=tint;c=direction;d=sprite;e=shade;
    }
}
