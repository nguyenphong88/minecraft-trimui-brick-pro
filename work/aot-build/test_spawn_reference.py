"""JVM-only control for the isolated spawn budget experiment, never native acceptance."""
import sys
import test_minecraft
sys.argv=[__file__,'--revision','r14','--reference','--world','--spawn-budget-study',
    '--heap-mib','512','--malloc-arenas','2','--small-netty-pools','--kernel49',
    '--seconds','1800','--label','spawn-agent2-study']
test_minecraft.main()
