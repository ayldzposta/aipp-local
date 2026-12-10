# AI++ Standard Library — v0.9.3

Proposed minimum API surface; not implemented. Signatures are interface notation, not guaranteed parsable source. Json, Socket, Response, Channel, Handle, Model, Capabilities are nominal library types requiring representation approval. Error variants below extend the proposed Error catalog; no implicit conversion. All I/O requires explicit capability; handles are explicitly closed, no GC finalizer. Limits apply before allocation and external effects; unsupported profiles return diagnostic at build or typed Unsupported at runtime. Each row specifies one minimum API, not the complete module.

| ID | Module | Profile | Signature | Fixture input | Expected result |
|---|---|---|---|---|---|
| LIB-001 | std.core | R1 | `print(value: String) -> Unit` | hello | stdout hello newline |
| LIB-002 | std.io | R3 | `read_line() -> Result[String?, Error]` | EOF | Ok(none) |
| LIB-003 | std.fs | R8 | `read_text(path: String) -> Result[String, Error]` | missing file | Err(NotFound) |
| LIB-004 | std.os | R8 | `platform() -> String` | Linux x86_64 | linux-x86_64 |
| LIB-005 | std.process | R8 | `run(program: String, args: List[String]) -> Result[Int, Error]` | unapproved program | Err(Denied) |
| LIB-006 | std.collections | R1 | `length[T](items: List[T]) -> Int` | empty list | 0 |
| LIB-007 | std.string | R1 | `byte_length(value: String) -> Int` | é | 2 |
| LIB-008 | std.math | R1 | `abs(value: Int) -> Int` | -3 | 3 |
| LIB-009 | std.decimal | R8 | `parse(value: String) -> Result[Decimal, Error]` | 1.25 | Ok(1.25d) |
| LIB-010 | std.time | R8 | `now_unix_ms() -> Result[Int, Error]` | mock clock 1000 | Ok(1000) |
| LIB-011 | std.regex | R8 | `is_match(pattern: String, text: String) -> Result[Bool, Error]` | a+, aaa | Ok(true) |
| LIB-012 | std.crypto | R8 | `sha256(data: List[Byte]) -> List[Byte]` | empty bytes | e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 hex |
| LIB-013 | std.encoding | R3 | `base64_encode(data: List[Byte]) -> String` | ASCII f | Zg== |
| LIB-014 | std.json | R3 | `parse(text: String) -> Result[Json, Error]` | duplicate JSON key | Err(InvalidInput) |
| LIB-015 | std.csv | R8 | `parse(text: String) -> Result[List[List[String]], Error]` | a,b CRLF | [[a,b]] |
| LIB-016 | std.net | R8 | `connect(host: String, port: Int) -> Result[Socket, Error]` | denied host | Err(Denied) |
| LIB-017 | std.http | R8 | `get(url: String) -> Result[Response, Error]` | denied URL | Err(Denied) |
| LIB-018 | std.sync | R8 | `channel[T](capacity: Int) -> Result[Channel[T], Error]` | -1 | Err(InvalidInput) |
| LIB-019 | std.async | R8 | `sleep_ms(duration: Int) -> Result[Unit, Error]` | -1 | Err(InvalidInput) |
| LIB-020 | std.log | R8 | `info(message: String) -> Result[Unit, Error]` | secret marker | redacted audit output |
| LIB-021 | std.test | R3 | `assert_true(value: Bool) -> Unit` | false | test failure |
| LIB-022 | std.compress | R8 | `decompress(data: List[Byte], max_bytes: Int) -> Result[List[Byte], Error]` | output exceeds limit | Err(Limit) |
| LIB-023 | std.ffi | R8 | `close(handle: Handle) -> Result[Unit, Error]` | already closed | Err(InvalidHandle) |
| LIB-024 | std.security | R8 | `check(action: String, resource: String) -> Result[Unit, Error]` | unlisted action | Err(Denied) |
| LIB-025 | std.ai | R3 | `ask(prompt: String) -> Result[String, Error]` | mock response hello | Ok(hello) |
| LIB-026 | std.ai.models | R3 | `resolve(alias: String) -> Result[Model, Error]` | unknown alias | Err(NotFound) |
| LIB-027 | std.ai.providers | R3 | `capabilities(alias: String) -> Result[Capabilities, Error]` | unknown capability | unknown status |
| LIB-028 | std.ai.prompt | R3 | `render(template: String, values: Map[String,String]) -> Result[String, Error]` | missing key | Err(InvalidInput) |
| LIB-029 | std.ai.agent | R7 | `run(goal: String, max_steps: Int) -> Result[String, Error]` | 0 steps | Err(Limit) |
| LIB-030 | std.ai.tools | R7 | `call(name: String, input: Json) -> Result[Json, Error]` | unapproved tool | Err(Denied) |
| LIB-031 | std.ai.memory | R7 | `get(key: String) -> Result[String?, Error]` | missing key | Ok(none) |
| LIB-032 | std.ai.context | R7 | `truncate(text: String, max_tokens: Int) -> Result[String, Error]` | negative limit | Err(InvalidInput) |
| LIB-033 | std.ai.embedding | R8 | `embed(text: String) -> Result[List[Float64], Error]` | unsupported model | Err(Unsupported) |
| LIB-034 | std.ai.vector | R8 | `cosine(a: List[Float64], b: List[Float64]) -> Result[Float64, Error]` | zero vector | Err(InvalidInput) |
| LIB-035 | std.ai.rag | R8 | `retrieve(query: String, limit: Int) -> Result[List[String], Error]` | negative limit | Err(InvalidInput) |
| LIB-036 | std.ai.vision | POST | `analyze(image: List[Byte]) -> Result[String, Error]` | unsupported model | Err(Unsupported) |
| LIB-037 | std.ai.audio | POST | `transcribe(audio: List[Byte]) -> Result[String, Error]` | unsupported model | Err(Unsupported) |
| LIB-038 | std.ai.cache | R8 | `get(key: String) -> Result[String?, Error]` | different tenant | Err(Denied) |
| LIB-039 | std.ai.security | R3 | `check_upload(data: String) -> Result[Unit, Error]` | upload disabled | Err(Denied) |
| LIB-040 | std.ai.eval | R8 | `exact_match(actual: String, expected: String) -> Bool` | a,b | false |
| LIB-041 | std.ai.test | R3 | `mock_response(text: String) -> Result[Unit, Error]` | hello | next mock response hello |
| LIB-042 | std.ai.cost | R3 | `remaining_usd() -> Result[Decimal, Error]` | budget 0 | Ok(0d) |
| LIB-043 | std.ai.mcp | R8 | `list_tools(endpoint: String) -> Result[List[String], Error]` | denied endpoint | Err(Denied) |
| LIB-044 | std.ai.workflow | R7 | `run(name: String, input: Json) -> Result[Json, Error]` | unknown workflow | Err(NotFound) |
| LIB-045 | std.ai.guard | R3 | `validate(value: Json, schema: Json) -> Result[Unit, Error]` | missing required field | Err(InvalidOutput) |
