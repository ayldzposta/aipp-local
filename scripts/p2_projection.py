"""Independent, exhaustive decoder of the pinned Rust Debug format for scalar MIR."""
import re

# Consume every field. Only diagnostic spans are discarded on the normal path.
INSTRUCTIONS = [
    (r"Const\((\d+), Int\((-?\d+)\)\)", ".lit {} (.int ({}))"),
    (r"Const\((\d+), Bool\((true|false)\)\)", ".lit {} (.bool {})"),
    (r"Copy\((\d+), (\d+)\)", ".copy {} {}"),
    (r'BinaryAt\((\d+), "\+", (\d+), (\d+), \(\d+, \d+\)\)', ".add {} {} {}"),
    (r'Binary\((\d+), "\+", (\d+), (\d+)\)', ".add {} {} {}"),
    (r"Invoke\(Some\((\d+)\), (\d+), \[\((\d+), (\d+)\)\], \(\d+, \d+\)\)",
     ".call (some {}) {} {} {}"),
    (r"Invoke\(None, (\d+), \[\((\d+), (\d+)\)\], \(\d+, \d+\)\)",
     ".call none {} {} {}"),
    (r"Print\((\d+)\)", ".print {}"),
]
TERMS = [
    (r"Jump\((\d+)\)", ".jump {}"),
    (r"Branch\((\d+), (\d+), (\d+)\)", ".branch {} {} {}"),
    (r"ReturnValue\((\d+)\)", ".ret (some {})"),
    (r"Return", ".ret none"),
]


def operation(text, rules):
    for pattern, template in rules:
        match = re.fullmatch(pattern, text, re.ASCII)
        if match:
            return template.format(*match.groups())
    raise ValueError("unsupported MIR operation " + text)


def instruction(text, spans):
    if spans and text.startswith("Binary"):
        binary = re.fullmatch(
            r'BinaryAt\((\d+), "([-+*/%])", (\d+), (\d+), \((\d+), (\d+)\)\)', text, re.ASCII)
        if not binary:
            raise ValueError("missing or unsupported arithmetic span")
        d, op, a, b, lo, hi = binary.groups()
        kind = {"+": "plus", "-": "minus", "*": "times", "/": "quotient", "%": "remainder"}[op]
        return f".arithmetic .{kind} {d} {a} {b} {lo} {hi}"
    return operation(text, INSTRUCTIONS)


def decode(dump, *, spans=False):
    match = re.fullmatch(r"Mir \{ slots: \[(.*?)\], blocks: \[(.+)\] \}", dump)
    if not match:
        raise ValueError("invalid MIR header")
    slots = match[1].split(", ") if match[1] else []
    if set(slots) - {"Int", "Bool"}:
        raise ValueError("unsupported slot")
    blocks = []
    for block in re.split(r", (?=Block \{)", match[2]):
        fields = re.fullmatch(r"Block \{ instructions: \[(.*)\], term: Some\((.+)\) \}", block)
        if not fields:
            raise ValueError("invalid block")
        instructions = re.split(r"(?<=\)), (?=[A-Z])", fields[1]) if fields[1] else []
        ops = [instruction(i, spans) for i in instructions]
        ops.append(operation(fields[2], TERMS))
        blocks.append("[" + ", ".join(ops) + "]")
    return len(slots), "[" + ", ".join(blocks) + "]"


def checked(stdout, pin, cases=()):
    lines = stdout.splitlines()
    baseline = pin.splitlines()
    count = len(baseline) // 2
    pinned = lines[:3*count]
    if not count or pinned[::3] != baseline[::2] or pinned[2::3] != baseline[1::2]:
        raise ValueError("fixture lowering or output drift")
    names = [line.split(" ", 1)[0] for line in baseline[::2]]
    names.extend(name for name, _, _ in cases)
    if len(lines) != 3*len(names) or len(set(names)) != len(names):
        raise ValueError("case inventory")
    programs = {}
    for index, name in enumerate(names):
        header, emitted, output = lines[3*index:3*index+3]
        label, dump = header.split(" ", 1)
        if label != name or not re.fullmatch("[a-zA-Z][a-zA-Z0-9]*", name):
            raise ValueError("case identity")
        width, body = decode(dump)
        if emitted != f"projection {width} {body}":
            raise ValueError("projection mismatch " + name)
        if index >= count and output != f"output {list(cases[index-count][2].encode())}":
            raise ValueError("scenario output " + name)
        if not re.fullmatch(r"output \[(?:[0-9]+(?:, [0-9]+)*)?\]", output):
            raise ValueError("invalid output")
        programs[name] = width, body, output.removeprefix("output ")
    return programs
