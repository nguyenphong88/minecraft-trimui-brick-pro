"""Native 1GiB world/save/reload candidate; independent disposable SD snapshot."""
import sys
from test_minecraft import main
sys.argv=['test_minecraft.py','--revision','r10','--heap-mib','192','--new-mib','16',
          '--malloc-arenas','2','--small-netty-pools','--supervised','--kernel49',
          '--world','--reload-world','--seconds','1800','--label','r10-pools-world']
main()
