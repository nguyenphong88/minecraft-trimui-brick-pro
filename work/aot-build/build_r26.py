import os
os.environ['BRICK_AOT_REVISION']='r26'
os.environ['BRICK_AOT_CHECKPOINT_SECONDS']='1800'
os.environ['BRICK_AOT_PHASE_CHECKPOINTS']='0'
from build_durable import main
main()
