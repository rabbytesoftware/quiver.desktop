import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import capture_look as c
c.SCENES={"fl":c.scene("first-launch",[("first-launch-away",[]),("first-launch-engine",[("click","first-launch.error.engine"),("away",)])],state="unreachable")}
c.main()
