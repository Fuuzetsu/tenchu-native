"""Translate the nine recovered NV2A model programs to WebGPU vertex stages."""
import re
import sys
from pathlib import Path

from vertex_shader import OPERAND, TARGET, CHANNELS, Instruction


def source(text):
    sign, bank, register, direct, offset, channels = OPERAND.fullmatch(text).groups()
    if bank:
        value = bank + register
    elif direct:
        value = f"draw.c[{direct}]"
    else:
        value = f"draw.c[joint + {offset}u]"
    if channels:
        value += "." + (channels * 4 if len(channels) == 1 else channels)
    return sign + value


def expression(op, operands):
    a, *rest = map(source, operands)
    if op in ("mov", "imov", "arl"):
        return a
    if op == "rcp":
        return f"vec4f(1.0 / ({a}).x)"
    if op == "rsq":
        return f"vec4f(inverseSqrt(max(1e-30, abs(({a}).x))))"
    if op == "lit":
        return f"lit({a})"
    b = rest[0]
    if op == "mad":
        return f"{a} * {b} + {rest[1]}"
    if op == "dp4":
        return f"vec4f(dot({a}, {b}))"
    if op == "dp3":
        return f"vec4f(dot(({a}).xyz, ({b}).xyz))"
    if op == "dph":
        return f"vec4f(dot(vec4f(({a}).xyz, 1.0), {b}))"
    if op == "min":
        return f"min({a}, {b})"
    if op in ("sge", "slt"):
        operator = ">=" if op == "sge" else "<"
        return f"select(vec4f(0.0), vec4f(1.0), {a} {operator} {b})"
    operator = {"add": "+", "mul": "*"}[op]
    return f"{a} {operator} {b}"


def program(path):
    name = path.stem
    text = path.read_text()
    inputs = ["@location(0) v0: vec4f", "@location(1) normal: vec4f", "@location(2) v2: vec4f"]
    if name not in ("vertex_color", "highlight", "legacy"):
        inputs += ["@location(3) indices: vec4i", "@location(4) v4: vec4f"]
    if name == "key_blend":
        inputs += ["@location(5) v5: vec4f", "@location(6) v6: vec4f", "@location(7) v7: vec4f"]
    print(f"@vertex fn vs_{name}({', '.join(inputs)}) -> Fragment {{")
    print("    let v1 = normal" + (".bgra" if name == "vertex_color" else "") + ";")
    if len(inputs) > 3:
        print("    let v3 = vec4f(indices);\n    var joint: u32;")
    for register in sorted(set(re.findall(r"\br\d+\b", text)) | {"oD0", "oD1", "oT0", "oT1"}):
        print(f"    var {register}: vec4f;")
    for i, line in enumerate(text.splitlines()):
        line = line.split("//")[0].strip()
        if not line:
            continue
        instruction = Instruction()
        writes = []
        for j, statement in enumerate(line.split("|")):
            instruction.issue(statement)
            op, args = statement.strip().split(None, 1)
            dst, *operands = (arg.strip() for arg in args.split(","))
            # WebGPU supplies the reciprocal W and viewport transformation.
            # Keep the original homogeneous position in the r12 output alias.
            if op == "rcc" or any(arg.startswith("c-") for arg in operands):
                continue
            result = f"v_{i}_{j}"
            print(f"    let {result} = {expression(op, operands)};")
            if op == "arl":
                writes.append(f"joint = u32(floor({result}.x));")
                continue
            for target in dst.split("+"):
                reg, mask, _ = TARGET.fullmatch(target).groups()
                if reg == "oPos":
                    reg = "r12"
                if mask and mask != CHANNELS:
                    writes.extend(f"{reg}.{c} = {result}.{c};" for c in mask)
                else:
                    writes.append(f"{reg} = {result};")
        # A paired MAC and ILU both read the old register values.
        for write in writes:
            print("    " + write)
    print("    return vertex(r12, oD0, oD1, oT0.xy, oT1.xy);\n}")


for shader in sorted(Path(sys.argv[1]).glob("*.vsh")):
    program(shader)
