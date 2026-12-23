"""Import this in a probe that runs the capture collector, here or in a child: `settled_killpg/usercustomize.py` says why (XTASK.26)."""
import os
from pathlib import Path
import runpy

HOOK = Path(__file__).resolve().parent / "settled_killpg"
runpy.run_path(str(HOOK / "usercustomize.py"))
if str(HOOK) not in os.environ.get("PYTHONPATH", "").split(os.pathsep):
    os.environ["PYTHONPATH"] = os.pathsep.join(filter(None, [str(HOOK), os.environ.get("PYTHONPATH")]))
