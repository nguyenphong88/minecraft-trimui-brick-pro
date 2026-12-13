"""Raw synthetic native GC/world diagnostic; not production-guard acceptance."""
import sys
from test_minecraft import main
sys.argv=['test_minecraft.py','--revision','r10','--heap-mib','192','--new-mib','8',
          '--malloc-arenas','2','--small-netty-pools','--gc-log','--separate-young-gc','--kernel49',
          '--world','--seconds','900','--label','r10-gc192']
main()
