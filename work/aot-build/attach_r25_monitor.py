"""Attach a new controller after an explicitly verified controller-only handoff."""
import os,runpy,sys
from pathlib import Path
here=Path(__file__).resolve().parent
os.environ['BRICK_AOT_ATTACH_EXISTING']='1'
os.environ['BRICK_AOT_CHECKPOINT_SECONDS']='1800'
os.environ['BRICK_AOT_PHASE_CHECKPOINTS']='0'
sys.argv=[str(here/'run_background.py'),'build-r25']
runpy.run_path(sys.argv[0],run_name='__main__')
