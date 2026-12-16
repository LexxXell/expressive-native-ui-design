#!/usr/bin/env python3
"""Measures what one running process costs (Linux, standard library only).

Usage: measure.py PID [--seconds 15] [--rounds 2] [--label NAME]

Prints one line per round: label, percent of one CPU core, voluntary and forced context switches per
second, resident memory in MiB. Bring the application into one state first (visible, minimized, hidden,
active, idle), wait until transitions have ended, and measure each state on its own. Run one measurement
at a time, and compare with the version before your change on the same computer.
"""
import argparse
import glob
import os
import time


def sample(pid):
    with open(f"/proc/{pid}/stat") as file:
        # The name in parentheses may contain spaces; user and system time are fields 14 and 15.
        fields = file.read().rpartition(")")[2].split()
    cpu = (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")
    switches = 0
    for path in glob.glob(f"/proc/{pid}/task/*/status"):
        try:
            with open(path) as file:
                switches += sum(int(line.split()[1]) for line in file if "ctxt_switches" in line)
        except FileNotFoundError:
            pass  # The thread has ended.
    return time.monotonic(), cpu, switches


def resident_mib(pid):
    with open(f"/proc/{pid}/status") as file:
        return next(int(line.split()[1]) / 1024 for line in file if line.startswith("VmRSS"))


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("pid", type=int)
    parser.add_argument("--seconds", type=float, default=15)
    parser.add_argument("--rounds", type=int, default=2)
    parser.add_argument("--label", default="")
    options = parser.parse_args()
    for _ in range(options.rounds):
        start, cpu_before, switches_before = sample(options.pid)
        time.sleep(options.seconds)
        end, cpu_after, switches_after = sample(options.pid)
        took = end - start
        print(f"{options.label}\t{100 * (cpu_after - cpu_before) / took:.1f} %\t"
              f"{(switches_after - switches_before) / took:.0f}/s\t{resident_mib(options.pid):.0f} MiB", flush=True)


if __name__ == "__main__":
    main()
