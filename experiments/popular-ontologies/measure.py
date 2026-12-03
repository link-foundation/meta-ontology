#!/usr/bin/env python3
"""Run one command under an address-space limit and say what it cost.

    measure.py <limit-kb> <stdout-file> <stderr-file> <command> [argument...]

Prints one line, `<exit> <milliseconds> <peak-kb>`: the exit status as a shell
would report it (128 + the signal number for a command a signal ended), the
wall clock time and the peak resident size the system accounted to the command
(`ru_maxrss` of `wait4`, exact however short the run is).
"""

import os
import resource
import sys
import time


def main(argv):
    if len(argv) < 5:
        sys.stderr.write(__doc__)
        return 2
    limit = int(argv[1]) * 1024
    out_path, err_path, command = argv[2], argv[3], argv[4:]
    start = time.monotonic_ns()
    pid = os.fork()
    if pid == 0:
        try:
            out = os.open(out_path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o644)
            err = os.open(err_path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o644)
            os.dup2(out, 1)
            os.dup2(err, 2)
            resource.setrlimit(resource.RLIMIT_AS, (limit, limit))
            os.execvp(command[0], command)
        except OSError as error:
            os.write(2, f"{command[0]}: {error}\n".encode())
        os._exit(127)
    _, status, usage = os.wait4(pid, 0)
    elapsed = (time.monotonic_ns() - start) // 1_000_000
    if os.WIFSIGNALED(status):
        code = 128 + os.WTERMSIG(status)
    else:
        code = os.WEXITSTATUS(status)
    print(code, elapsed, usage.ru_maxrss)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
