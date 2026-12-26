"""Compare two executables with warm caches and alternating launch order."""
import csv
import os
import resource
import statistics
import subprocess
import sys
import time

blood, rust = sys.argv[1:]
for path in (blood, rust):
    print(path, os.path.getsize(path), "bytes")
with open("timings.csv", "w", newline="") as file:
    writer = csv.writer(file)
    writer.writerow(["case", "pair", "blood_ns", "rust_ns"])
    for case, args in [("full", []), ("version", ["--version"])]:
        outputs = [subprocess.check_output([p, *args]) for p in (blood, rust)]
        if outputs[0] != outputs[1]:
            raise SystemExit("Output differs. Check live readings and compare manually before retrying.")
        samples = [[], []]
        cpu = [[], []]
        for i in range(-20, 300):
            for j in (i % 2, 1 - i % 2):
                cmd = [(blood, rust)[j], *args]
                before = resource.getrusage(resource.RUSAGE_CHILDREN)
                start = time.perf_counter_ns()
                subprocess.run(cmd, stdout=subprocess.DEVNULL, check=True)
                ns = time.perf_counter_ns() - start
                if i >= 0:
                    samples[j].append(ns)
                    after = resource.getrusage(resource.RUSAGE_CHILDREN)
                    cpu[j].append((after.ru_utime - before.ru_utime +
                                   after.ru_stime - before.ru_stime) * 1000)
            if i >= 0:
                writer.writerow([case, i, samples[0][-1], samples[1][-1]])
        for name, values in zip(("Blood", "Rust"), samples):
            print(case, name, "median/p95 ms", statistics.median(values) / 1e6,
                  sorted(values)[284] / 1e6)
        print("median child CPU ms", *map(statistics.median, cpu))
        print("Rust wins", sum(r < b for b, r in zip(*samples)), "/ 300")
