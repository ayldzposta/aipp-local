# Experimental core library 0.0.5
All 16 builtins are prelude names; supported imports are accepted but do not create namespaces. Qualified calls are not implemented. User functions cannot redefine builtin names. Local bindings shadow calls and are rejected as non-callable.
- core: print/println(Int|Bool|String) -> Unit (both newline), assert(Bool), panic(String) (fixed diagnostic, no message disclosure).
- math: abs(Int), min(Int,Int), max(Int,Int) -> Int; checked overflow.
- string: byte_length(String) -> Int (UTF-8 bytes), len(String) -> Int (Unicode scalar count), trim(String), contains(String,String) -> Bool, replace(String,String,String) -> String (literal non-overlapping replacement, empty pattern allowed).
- collections: length(List[T]), len(List[T]) -> Int; push(List[T],T), pop(List[T]) -> List[T]. Value-copy operations; pop removes last item, empty list unchanged. No mutation or returned removed element.
- convert: to_string(Int|Bool|String) -> String.
- Deferred: parse_int and read_line require Result runtime; read_line is R3 per LIB-002. No filesystem/network access added.
Baseline LIB-001/006/007/008 are partially implemented, not verified. Extra APIs and prelude rules are proposed experimental choices. Replacement output capped at 1 MiB, push length at 10000; not global memory limits. No sandbox. Existing runtime limitations remain.
