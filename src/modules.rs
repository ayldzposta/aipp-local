//! Canonical import graph discovery. Does not link module exports.
use crate::{Diagnostic,parser::parse};
use std::{path::{Path,PathBuf},collections::{HashSet,HashMap},fs};
fn err(code:&'static str,message:&'static str)->Diagnostic{Diagnostic{code,start:0,end:0,message}}
pub fn discover(root:&Path,entry:&Path)->Result<Vec<PathBuf>,Diagnostic>{
 let root=root.canonicalize().map_err(|_|err("MOD001","invalid project root"))?;
 let mut graph=Graph{root,active:HashSet::new(),done:HashSet::new(),order:vec![]};graph.visit(entry,0)?;Ok(graph.order)
}
struct Graph{root:PathBuf,active:HashSet<PathBuf>,done:HashSet<PathBuf>,order:Vec<PathBuf>}
impl Graph{fn visit(&mut self,path:&Path,depth:usize)->Result<(),Diagnostic>{
 if depth>64{return Err(err("MOD005","module graph limit"));}
 let p=path.canonicalize().map_err(|_|err("MOD001","module not found"))?;
 if !p.starts_with(&self.root)||!p.is_file(){return Err(err("MOD002","module outside project or not a file"));}
 if self.done.contains(&p){return Ok(());}if self.active.contains(&p){return Err(err("MOD003","circular import"));}if self.done.len()+self.active.len()>=256{return Err(err("MOD005","module graph limit"));}if !self.active.insert(p.clone()){return Err(err("MOD003","circular import"));}
 let file=fs::File::open(&p).map_err(|_|err("MOD001","module read failed"))?;
 use std::io::Read;let mut bytes=Vec::new();file.take(1048577).read_to_end(&mut bytes).map_err(|_|err("MOD001","module read failed"))?;if bytes.len()>1048576{return Err(err("MOD005","module size limit"));}
 let ast=parse(&bytes)?;let mut aliases=HashMap::new();
 for d in ast.children.iter().filter(|d|d.kind=="import"){let parts:Vec<_>=d.children.iter().map(|x|x.text.as_str()).collect();let alias=parts.last().unwrap();let name=parts.join(".");if let Some(old)=aliases.insert(*alias,name.clone()){if old!=name{return Err(err("MOD004","import alias collision"));}}
 if parts[0]=="std"{if parts.len()!=2||!crate::stdlib::module(parts[1]){return Err(err("MOD001","unknown standard module"));}continue;}
 let mut target=self.root.clone();for part in parts{target.push(part);}target.set_extension("aipp");self.visit(&target,depth+1)?;}
 self.active.remove(&p);self.done.insert(p.clone());self.order.push(p);Ok(())}}
