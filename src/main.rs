use std::{env,fs,process::ExitCode};
fn main()->ExitCode {
 std::panic::set_hook(Box::new(|_| eprintln!("ICE001: internal compiler panic")));
 match std::panic::catch_unwind(entry){Ok(code)=>code,Err(_)=>ExitCode::from(101)}
}
fn entry()->ExitCode {
 let mut args:Vec<_>=env::args_os().skip(1).collect();
 if args.first().map(|x|x=="--allow-read").unwrap_or(false){
  if args.len()!=4{eprintln!("Usage: aiplus --allow-read DIR COMMAND FILE");return ExitCode::from(2)}
  let root=std::path::PathBuf::from(args.remove(1));args.remove(0);
  return match aiplus::resource::with_read_root(&root,||dispatch(args)){Ok(x)=>x,Err(e)=>{eprintln!("resource grant: {e}");ExitCode::from(2)}};
 }
 dispatch(args)
}
fn dispatch(args:Vec<std::ffi::OsString>)->ExitCode {
 if args.len()==1 && args[0]=="--version" {println!("aiplus {}",env!("CARGO_PKG_VERSION"));return ExitCode::SUCCESS;}
 if args.len()==1 && args[0]=="--help" {println!("Usage: aiplus tokens|ast|syntax|check|run|specializations|modules|hir|mir|run-mir|verify-mir|check-project|run-project|run-project-mir FILE.aipp\n       aiplus --version");return ExitCode::SUCCESS;}
 if args.len()!=2 || (args[0]!="tokens" && args[0]!="ast" && args[0]!="check" && args[0]!="syntax" && args[0]!="run" && args[0]!="specializations" && args[0]!="modules" && args[0]!="hir" && args[0]!="mir" && args[0]!="run-mir" && args[0]!="verify-mir" && args[0]!="check-project" && args[0]!="run-project" && args[0]!="run-project-mir") {eprintln!("Usage: aiplus tokens|ast|syntax|check|run|specializations|modules|hir|mir|run-mir|verify-mir|check-project|run-project|run-project-mir FILE.aipp");return ExitCode::from(2);}
 let path=std::path::Path::new(&args[1]);
 // A declared lock must not silently be ignored by the development CLI.
 let parent=path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(std::path::Path::new("."));
 let canonical=match parent.canonicalize(){Ok(p)=>p,Err(_)=>{eprintln!("TBC002: cannot resolve source directory");return ExitCode::from(1)}};
 for dir in canonical.ancestors(){
  let dir=if dir.as_os_str().is_empty(){std::path::Path::new(".")}else{dir};
  match fs::symlink_metadata(dir.join("aiplus.lock.json")){
   Ok(_)=>{eprintln!("TBC002: locked project requires verified snapshot wrapper");return ExitCode::from(1)},
   Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{},
   Err(_)=>{eprintln!("TBC002: cannot inspect lock declaration");return ExitCode::from(1)}
  }
 }
 if args[0]=="hir" || args[0]=="check-project" || args[0]=="run-project" || args[0]=="run-project-mir" {
 let root=path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(std::path::Path::new("."));
 let result=aiplus::linking::link(root,path).and_then(|linked|{if args[0]=="run-project-mir"{aiplus::mir::lower_ast(linked.ast).and_then(|m|aiplus::mir::run(&m,std::io::stdout().lock()))}else if args[0]=="run-project"{aiplus::runtime::run_ast(linked.ast,std::io::stdout().lock())}else{let ir=aiplus::semantic::typed_ir(linked.ast)?;if args[0]=="hir"{println!("{:#?}\n{:#?}",linked.sources,ir);}else{println!("project semantic OK");}Ok(())}});
 return match result{Ok(())=>ExitCode::SUCCESS,Err(e)=>{eprintln!("{}..{}: {}: {}",e.start,e.end,e.code,e.message);ExitCode::from(1)}};
 }
 if args[0]=="modules" {let root=path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(std::path::Path::new("."));return match aiplus::modules::discover(root,path){Ok(paths)=>{for p in paths{println!("{}",p.display());}ExitCode::SUCCESS},Err(e)=>{eprintln!("{}: {}",e.code,e.message);ExitCode::from(1)}};}
 let bytes=match fs::read(path){Ok(b)=>b,Err(e)=>{eprintln!("{}: {e}",path.display());return ExitCode::from(2);}};
 if args[0]=="mir" || args[0]=="run-mir" || args[0]=="verify-mir" {return match aiplus::mir::lower(&bytes).and_then(|m|{if args[0]=="run-mir"{aiplus::mir::run(&m,std::io::stdout().lock())}else{if args[0]=="mir"{println!("{m:#?}");}else{println!("MIR verified");}Ok(())}}){Ok(())=>ExitCode::SUCCESS,Err(e)=>{eprintln!("{}:{}..{}: {}: {}",path.display(),e.start,e.end,e.code,e.message);ExitCode::from(1)}};}
 if args[0]=="specializations" {return match aiplus::semantic::specializations(&bytes){Ok(items)=>{for i in items{println!("{} {:?}",i.function,i.args);}ExitCode::SUCCESS},Err(e)=>{eprintln!("{}: {}",e.code,e.message);ExitCode::from(1)}};}
 if args[0]=="run" {return match aiplus::runtime::run(&bytes,std::io::stdout().lock()){Ok(())=>ExitCode::SUCCESS,Err(e)=>{eprintln!("{}:{}..{}: {}: {}",path.display(),e.start,e.end,e.code,e.message);ExitCode::from(1)}};}
 if args[0]!="tokens" {return match if args[0]=="check" {aiplus::semantic::check(&bytes)} else {aiplus::parser::parse(&bytes)}{Ok(ast)=>{if args[0]=="ast" {println!("{ast:#?}");}else{println!("{} OK",if args[0]=="check" {"semantic"}else{"syntax"});}ExitCode::SUCCESS},Err(e)=>{eprintln!("{}:{}..{}: {}: {}",path.display(),e.start,e.end,e.code,e.message);ExitCode::from(1)}};}
 match aiplus::lex(&bytes){Ok(tokens)=>{for t in tokens {println!("{:?}\t{}..{}\t{:?}",t.kind,t.start,t.end,t.text);}ExitCode::SUCCESS},Err(e)=>{eprintln!("{}:{}..{}: {}: {}",path.display(),e.start,e.end,e.code,e.message);ExitCode::from(1)}}
}
