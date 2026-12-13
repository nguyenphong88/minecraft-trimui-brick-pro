"""Lower heap after measured heap192 RSS pressure; same safety threshold."""
import sys
from test_minecraft import main
sys.argv=['test_minecraft.py','--revision','r10','--heap-mib','160','--new-mib','16',
          '--malloc-arenas','2','--small-netty-pools','--supervised','--kernel49',
          '--world','--reload-world','--seconds','1800','--label','r10-h160-pools-world']
main()
