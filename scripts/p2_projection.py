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


def decode(dump):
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
        ops = [operation(i, INSTRUCTIONS) for i in instructions]
        ops.append(operation(fields[2], TERMS))
        blocks.append("[" + ", ".join(ops) + "]")
    return len(slots), "[" + ", ".join(blocks) + "]"


def checked(stdout, pin):
    lines = stdout.splitlines()
    if len(lines) != 6 or lines[::3] != pin.splitlines()[::2] or lines[2::3] != pin.splitlines()[1::2]:
        raise ValueError("fixture lowering or output drift")
    programs = {}
    for header, emitted in zip(lines[::3], lines[1::3]):
        name, dump = header.split(" ", 1)
        width, body = decode(dump)
        if emitted != f"projection {width} {body}":
            raise ValueError("projection mismatch " + name)
        programs[name] = width, body
    if list(programs) != ["add", "nested"]:
        raise ValueError("case inventory")
    return programs
