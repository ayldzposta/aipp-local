//! Shared intrinsic registry. No external dependencies or host input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Builtin { Print, Println, Assert, Panic, Abs, Min, Max, ByteLength, Len, Trim, Contains, Replace, Length, Push, Pop, ToString, FileOpen, FileRead, FileClose, FileClosed }
pub fn resolve(name: &str) -> Option<Builtin> {
 use Builtin::*;
 Some(match name { "print"=>Print,"println"=>Println,"assert"=>Assert,"panic"=>Panic,"abs"=>Abs,"min"=>Min,"max"=>Max,"byte_length"=>ByteLength,"len"=>Len,"trim"=>Trim,"contains"=>Contains,"replace"=>Replace,"length"=>Length,"push"=>Push,"pop"=>Pop,"file_open"=>FileOpen,"file_read"=>FileRead,"file_close"=>FileClose,"file_closed"=>FileClosed,"to_string"=>ToString,_=>return None })
}
pub fn module(name: &str) -> bool { matches!(name,"core"|"math"|"string"|"collections"|"convert"|"io") }
