"""Diagnostic only: measure prepared DFU menu memory despite known Netty failure."""
import sys
from test_minecraft import main
sys.argv=['test_minecraft.py','--revision','r9','--heap-mib','192','--new-mib','16',
          '--malloc-arenas','2','--supervised','--kernel49','--quit-menu','--seconds','600','--label','r9-dfu-mem']
main()
