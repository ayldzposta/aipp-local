"""Check recorded Result observations and challenge their input bindings."""
from pathlib import Path
from contextlib import redirect_stdout
from io import StringIO
import json
import sys
from p2_result import CASES, compare


def load(folder):
    return ((folder / "events.txt").read_text().splitlines(),
            (folder / "audit.txt").read_text().splitlines())


def evaluate(rows, trace):
    records, slots = iter(trace), iter(rows)
    with redirect_stdout(StringIO()):
        bodies = [compare(name, *case, records, slots) for name, case in CASES.items()]
    if next(records, None) is not None or next(slots, None) is not None:
        raise ValueError("trailing observations")
    return "".join(bodies)


def challenge(folder):
    rows, trace = load(folder)
    proof = (folder / "Result.lean").read_text()
    if evaluate(rows, trace) not in proof:
        raise ValueError("mismatched certificate")
    for label, name, start, replacement in [
        ("missing pending signal", "localPanic", "vm pending", []),
        ("lost producer", "innerDouble", "producer ", []),
        ("invalidated outer slot", "innerDouble", "cancel ", ["cancel 1 0", "slot Some(Managed(Handle(1)))"]),
        ("missing cancellation", "localPanic", "cancel ", []),
        ("stale result after fault", "innerLate", "vm cancel", ["vm restore"]),
        ("wrong Err tag", "localPanic", "pending ", ["pending propagation Ok 42"]),
        ("changed inner payload", "innerDouble", "pending ", ["pending propagation Err 7"]),
        ("wrong producer handle", "innerLate", "producer ", ["producer Some(Managed(Handle(0)))"]),
        ("early write", "localDivide", "cancel ", ["write Some(Managed(Handle(1)))", "cancel 1 0"]),
        ("duplicate commit", "innerClean", "vm commit", ["vm commit", "vm commit"]),
        ("stale caller slot", "innerPanic", "slot ", ["slot Some(Managed(Handle(1)))"]),
        ("dropped restore", "localLate", "vm restore", []),
    ]:
        begin = rows.index("begin " + name)
        end = next((i for i in range(begin+1, len(rows)) if rows[i].startswith("begin ")), len(rows))
        index = next(i for i in range(begin, end) if rows[i].startswith(start))
        changed = rows[:index] + replacement + rows[index+1:]
        try:
            evaluate(changed, trace)
        except (ValueError, StopIteration) as e:
            print("rejected", label, str(e), file=sys.stderr)
        else:
            raise ValueError("accepted " + label)
    coverage = {}
    for name, (mode, actions, _) in CASES.items():
        i = trace.index("begin " + name)
        end = next(j for j in range(i, len(trace)) if trace[j].startswith("output "))
        r = trace[i:end]
        coverage[name] = dict(route="propagation" if mode.startswith("err") else "ordinary",
                              terminal=trace[end+1], producer="producer" in r,
                              outer_transfer="transfer" in r, tac=r[1].split()[1],
                              interrupted=any(x.startswith("interrupted ") for x in r))
    print(json.dumps(coverage, indent=2))


if __name__ == "__main__":
    challenge(Path(sys.argv[1]))
