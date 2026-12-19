"""Deterministic scalar scenarios with independent expected bytes."""


def scenarios(extra=()):
    values = (0, 8, 9, 10, 99, 999, 9223372036854775806)
    for n in dict.fromkeys((*values, *extra)):
        if not 0 <= n < 2**63 - 1:
            raise ValueError("increment requires a nonnegative input with an in-range i64 sum")
        yield f"increment{n}", (
            f"fn inc(x:Int)->Int{{return x+1}}\nfn main(){{print(inc({n}))}}"
        ), f"{n+1}\n"
    for b in ("false", "true"):
        yield f"select{b}", (
            "fn choose(b:Bool)->Int{if b{return 11}else{return 22}}\n"
            f"fn main(){{print(choose({b}))}}"
        ), "11\n" if b == "true" else "22\n"
        yield f"silent{b}", (
            "fn maybe(b:Bool)->Unit{if b{print(7);return}}\n"
            f"fn main(){{maybe({b})}}"
        ), "7\n" if b == "true" else ""
    for depth in (1, 2, 4):
        functions = ["fn f0(x:Int)->Int{return x+1}"]
        for i in range(1, depth):
            functions.append(f"fn f{i}(x:Int)->Int{{return f{i-1}(x)+1}}")
        functions.append(f"fn main(){{print(f{depth-1}(8));print(f{depth-1}(0))}}")
        yield f"chain{depth}", "\n".join(functions), f"{8+depth}\n{depth}\n"
