"""Owned process-group anchor for compatibility checks (internal entry point).

The supervisor remains alive after the candidate exits. It reports the candidate
status over a private pipe and blocks on a separate control pipe. The controller
then kills this still-owned group before reaping its leader. No historical helper
code is loaded, and no candidate-authored command string is interpreted.
"""

import os
import struct
import subprocess
import sys
import signal
import threading


def main():
    control, status = int(sys.argv[1]), int(sys.argv[2])
    candidate = subprocess.Popen(sys.argv[3:], stdin=subprocess.DEVNULL, close_fds=True)
    def watch_controller():
        # EOF also occurs if the controller is terminated before its finally
        # block. This supervisor is still the live group leader, so it can stop
        # its owned group without a PID/PGID reuse window.
        try:
            os.read(control, 1)
        finally:
            os.killpg(os.getpid(), signal.SIGKILL)
    threading.Thread(target=watch_controller, daemon=True).start()
    os.write(status, struct.pack("!i", candidate.wait()))
    # Stay alive until the controller's final signal, or the watchdog's signal
    # on controller loss. No polling, sleep, or terminal input.
    threading.Event().wait()


if __name__ == "__main__":
    main()
