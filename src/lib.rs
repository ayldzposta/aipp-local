//! AI++ experimental lexical frontend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind { Id, Keyword, Int, Float, Dec, String, Symbol, Sep, Eof }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token { pub kind: Kind, pub text: String, pub start: usize, pub end: usize }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic { pub code: &'static str, pub start: usize, pub end: usize, pub message: &'static str }
const KEYWORDS: &[&str] = &["import","fn","struct","enum","impl","self","let","var","return","if","else","while","for","in","defer","true","false","none"];
const SYMBOLS: &[&str] = &["..=","->","+=","-=","??","||","&&","==","!=","<=",">=","..","{","}","(",")","[","]",",",":",".","?","=","<",">","+","-","*","/","%","!"];
fn token(kind: Kind, s: &str, start: usize, end: usize) -> Token { Token { kind, text:s[start..end].into(), start,end } }
fn error(code: &'static str, start: usize, end: usize, message: &'static str) -> Diagnostic { Diagnostic {code,start,end,message} }
/// Byte offsets are half-open, in the original source (including CRLF).
pub fn lex(bytes: &[u8]) -> Result<Vec<Token>, Diagnostic> {
    let s = std::str::from_utf8(bytes).map_err(|e| error("LEX001",e.valid_up_to(),e.valid_up_to()+e.error_len().unwrap_or(bytes.len()-e.valid_up_to()),"invalid UTF-8"))?;
    let b=s.as_bytes(); let mut i=0; let mut raw=Vec::new();
    while i<b.len() {
        let a=i;
        let kind=match b[i] {
            b' '|b'\t' => {i+=1;continue;},
            b'\n' => {i+=1;Kind::Sep},
            b'\r' if b.get(i+1)==Some(&b'\n') => {i+=2;Kind::Sep},
            b';' => {i+=1;Kind::Sep},
            b'/' if b.get(i+1)==Some(&b'/') => {i+=2;while i<b.len() && b[i]!=b'\n' && b[i]!=b'\r' {i+=1;}continue;},
            b'A'..=b'Z'|b'a'..=b'z'|b'_' => {i+=1;while i<b.len() && (b[i].is_ascii_alphanumeric()||b[i]==b'_'){i+=1;} if KEYWORDS.contains(&&s[a..i]) {Kind::Keyword}else{Kind::Id}},
            b'0'..=b'9' => {i+=1;while i<b.len() && b[i].is_ascii_digit(){i+=1;} let mut k=Kind::Int; if b.get(i)==Some(&b'.') && b.get(i+1).is_some_and(|x|x.is_ascii_digit()){i+=1;while i<b.len() && b[i].is_ascii_digit(){i+=1;}k=Kind::Float;} if matches!(b.get(i),Some(b'e'|b'E')){let mut j=i+1;if matches!(b.get(j),Some(b'+'|b'-')){j+=1;}let start=j;while b.get(j).is_some_and(|x|x.is_ascii_digit()){j+=1;}if j>start&&b.get(j)==Some(&b'd'){i=j;}} if b.get(i)==Some(&b'd'){i+=1;k=Kind::Dec;} k},
            b'"' => {i+=1;loop {match b.get(i).copied(){None=>return Err(error("LEX002",a,i,"unterminated string")),Some(b'\n'|b'\r')=>return Err(error("LEX002",a,i,"newline in string")),Some(b'"')=>{i+=1;break;},Some(b'\\')=>{let p=i;i+=1;match b.get(i).copied(){Some(b'n'|b'r'|b't'|b'\\'|b'"')=>i+=1,_=>return Err(error("LEX003",p,i,"invalid string escape"))}},_=>i+=1}} Kind::String},
            _=> {if let Some(op)=SYMBOLS.iter().find(|op|s[a..].starts_with(**op)){i+=op.len();Kind::Symbol}else{let n=s[a..].chars().next().unwrap().len_utf8();return Err(error("LEX004",a,a+n,"unexpected character"));}}
        }; raw.push(token(kind,s,a,i));
    }
    // Newline decisions use adjacent significant tokens; parser owns syntax validity.
    let mut out:Vec<Token>=Vec::new(); let mut depth:Vec<&str>=Vec::new(); let mut j=0;
    while j<raw.len(){let t=&raw[j]; if t.kind==Kind::Sep {
        let first=j; while j<raw.len() && raw[j].kind==Kind::Sep {j+=1;}
        let explicit=raw[first..j].iter().find(|x|x.text==";");
        let prev=out.last();let next=raw.get(j);
        let complete=prev.is_some_and(|p|matches!(p.kind,Kind::Id|Kind::Int|Kind::Float|Kind::Dec|Kind::String)||matches!(p.text.as_str(),"true"|"false"|"none"|"self"|"return"|")"|"]"|"}"|"?"|"{"));
        let continuation=next.is_some_and(|n|matches!(n.text.as_str(),"."|"{"|"else"));
        if explicit.is_some() || (depth.is_empty() && complete && !continuation && next.is_some()) {let mut sep=explicit.unwrap_or(&raw[first]).clone();sep.text=";".into();out.push(sep);} continue;
    }
    match t.text.as_str(){"("=>depth.push(")"),"["=>depth.push("]"),")"|"]"=>{if depth.last().copied()==Some(t.text.as_str()){depth.pop();}},_=>{}}
    out.push(t.clone());j+=1;
    }
    out.push(token(Kind::Eof,s,s.len(),s.len()));Ok(out)
}

pub mod parser;
pub mod semantic;
pub mod runtime;

pub mod stdlib;
#[cfg(not(feature="arena-backend"))]
pub mod heap;
#[cfg(feature="arena-backend")]
#[path="arena_heap.rs"]
pub mod heap;
#[cfg(not(feature="arena-backend"))]
pub mod arena_heap;

pub mod specialize;
pub mod modules;
pub mod ir;
pub mod linking;
pub mod mir;

pub mod decimal;

pub mod resource;

pub mod arena;

pub mod resource_analysis;

pub mod flow_resource;

pub mod exceptional;

pub mod exceptional_machine;

pub mod cleanup_audit;

pub mod independent_liveness;
pub mod safepoint_audit;

pub mod small_state;

pub mod heap_provenance;
pub mod independent_exceptional;
pub mod resource_accounting;

pub mod semantic_correspondence;

pub mod esl;
