//! Shared read-only resources. Language access requires an explicit host grant.
use std::{cell::{Cell,RefCell},rc::Rc,fs::File,io::{self,Read},path::{Path,Component}};
thread_local! {static ROOT: RefCell<Option<Grant>> = RefCell::new(None); static OPEN: Cell<usize> = Cell::new(0); static SHARED: Cell<usize> = Cell::new(0); static BUDGET: RefCell<Option<Rc<Budget>>> = RefCell::new(None);}
#[derive(Clone)] struct Grant { root:Rc<File>, max_open:usize, max_read:usize }
const MAX_OPEN:usize=64;
const MAX_READ:usize=1_048_576;

fn denied()->io::Error{io::Error::new(io::ErrorKind::PermissionDenied,"resource access denied")}
/// Scoped host grant; restores the previous grant even during Rust unwinding.
pub fn with_read_root<T>(root:&Path,f:impl FnOnce()->T)->io::Result<T>{
 with_read_limits(root,MAX_OPEN,MAX_READ,f)
}
/// Trusted host config; limits are per thread, read limit per operation.
pub fn with_read_limits<T>(root:&Path,max_open:usize,max_read:usize,f:impl FnOnce()->T)->io::Result<T>{
 if max_open==0||max_open>MAX_OPEN||max_read==0||max_read>MAX_READ{return Err(denied())}
 let root=File::open(root)?;if !root.metadata()?.is_dir(){return Err(denied())}
 struct Restore(Option<Grant>);impl Drop for Restore{fn drop(&mut self){ROOT.with(|r|{r.replace(self.0.take());});}}
 let _guard=Restore(ROOT.with(|r|r.replace(Some(Grant{root:Rc::new(root),max_open,max_read}))));Ok(f())
}
// Linux openat2 resolves the complete path relative to a pinned directory fd.
// No check-then-open fallback: unsupported kernels/platforms deny access.
#[cfg(all(target_os="linux",any(target_arch="x86_64",target_arch="aarch64")))]
fn confined_open(root:&File,path:&Path)->io::Result<File>{
 use std::{ffi::CString,os::{unix::ffi::OsStrExt,fd::{AsRawFd,FromRawFd}},os::raw::{c_long,c_int}};
 #[repr(C)] struct How{flags:u64,mode:u64,resolve:u64}
 extern "C"{fn syscall(number:c_long,...)->c_long;}
 let path=CString::new(path.as_os_str().as_bytes()).map_err(|_|denied())?;
 // O_CLOEXEC | O_NONBLOCK; RESOLVE_BENEATH | NO_SYMLINKS | NO_MAGICLINKS | NO_XDEV.
 let how=How{flags:0x80000|0x800,mode:0,resolve:0x08|0x04|0x02|0x01};
 let fd=unsafe{syscall(437,root.as_raw_fd(),path.as_ptr(),&how as *const How,std::mem::size_of::<How>())};
 if fd<0{return Err(io::Error::last_os_error())}let file=unsafe{File::from_raw_fd(fd as c_int)};
 use std::os::unix::fs::MetadataExt;let meta=file.metadata()?;if !meta.is_file()||meta.nlink()!=1{return Err(denied())}Ok(file)
}
#[cfg(not(all(target_os="linux",any(target_arch="x86_64",target_arch="aarch64"))))]
fn confined_open(_: &File,_:&Path)->io::Result<File>{Err(denied())}
#[derive(Debug)] struct OpenFile(File,usize);
impl Drop for OpenFile{fn drop(&mut self){let _=OPEN.try_with(|n|n.set(n.get()-1));}}
#[derive(Debug)] enum ResourceState { Open(OpenFile), Closed }
#[derive(Debug)] struct Budget { limit:usize, used:Cell<usize> }
/// Explicit host opt-in partition of the existing logical managed budget.
/// Nested VM scopes receive independent counters; escaped handles retain their charge.
pub fn with_shared_budget<T>(bytes:usize,f:impl FnOnce()->T)->io::Result<T>{
 if bytes>1024*1024{return Err(denied())}
 struct Restore(Option<Rc<Budget>>);impl Drop for Restore{fn drop(&mut self){BUDGET.with(|b|{b.replace(self.0.take());});}}
 let _guard=Restore(BUDGET.with(|b|b.replace(Some(Rc::new(Budget{limit:bytes,used:Cell::new(0)})))));Ok(f())
}
pub fn scoped_shared_bytes()->usize{BUDGET.with(|b|b.borrow().as_ref().map(|b|b.used.get()).unwrap_or(0))}
pub(crate) fn managed_budget()->usize{64*1024*1024-BUDGET.with(|b|b.borrow().as_ref().map(|b|b.limit).unwrap_or(0))}
pub(crate) fn partitioned()->bool{BUDGET.with(|b|b.borrow().is_some())}
#[derive(Debug)] struct SharedState(RefCell<ResourceState>,Option<Rc<Budget>>);
impl Drop for SharedState {fn drop(&mut self){let _=SHARED.try_with(|n|n.set(n.get()-1));if let Some(b)=&self.1{b.used.set(b.used.get()-state_bytes());}}}
impl std::ops::Deref for SharedState {type Target=RefCell<ResourceState>;fn deref(&self)->&Self::Target{&self.0}}
#[derive(Clone,Debug)] pub struct FileHandle(Rc<SharedState>);
impl PartialEq for FileHandle {fn eq(&self,other:&Self)->bool{Rc::ptr_eq(&self.0,&other.0)}}
fn state_bytes()->usize{std::mem::size_of::<SharedState>()+2*std::mem::size_of::<usize>()}
impl FileHandle {
 pub fn open_language(path:&Path)->io::Result<Self>{
  let root=ROOT.with(|r|r.borrow().clone()).ok_or_else(denied)?;
  if path.as_os_str().is_empty()||path.components().any(|c|!matches!(c,Component::Normal(_))){return Err(denied())}
  if OPEN.with(|n|n.get()>=root.max_open){return Err(io::Error::new(io::ErrorKind::Other,"open file quota"))}
  let f=confined_open(&root.root,path)?;Self::register(f,root.max_read)
 }
 fn register(f:File,max_read:usize)->io::Result<Self>{let budget=BUDGET.with(|b|b.borrow().clone());if let Some(b)=&budget{let next=b.used.get().checked_add(state_bytes()).ok_or_else(denied)?;if next>b.limit{return Err(denied())}b.used.set(next);}OPEN.with(|n|n.set(n.get()+1));SHARED.with(|n|n.set(n.get()+1));Ok(Self(Rc::new(SharedState(RefCell::new(ResourceState::Open(OpenFile(f,max_read))),budget))))}
 pub fn open_read(path:&Path)->io::Result<Self>{
  if OPEN.with(|n|n.get()>=MAX_OPEN){return Err(io::Error::new(io::ErrorKind::Other,"open file quota"))}
  if !std::fs::metadata(path)?.is_file(){return Err(denied())}let f=File::open(path)?;if !f.metadata()?.is_file(){return Err(denied())}
  Self::register(f,MAX_READ)
 }
 pub fn read_text(&self)->io::Result<String>{let mut state=self.0.borrow_mut();let ResourceState::Open(file)=&mut *state else{return Err(io::Error::new(io::ErrorKind::BrokenPipe,"resource closed"))};let limit=file.1;let mut bytes=Vec::new();file.0.by_ref().take(limit as u64+1).read_to_end(&mut bytes)?;if bytes.len()>limit{return Err(io::Error::new(io::ErrorKind::InvalidData,"resource size limit"));}String::from_utf8(bytes).map_err(|_|io::Error::new(io::ErrorKind::InvalidData,"invalid UTF-8"))}
 pub fn close(&self){drop(std::mem::replace(&mut *self.0.borrow_mut(),ResourceState::Closed));}
 pub fn read(&self,buf:&mut [u8])->io::Result<usize>{match &mut *self.0.borrow_mut(){ResourceState::Open(f)=>f.0.read(buf),ResourceState::Closed=>Err(io::Error::new(io::ErrorKind::BrokenPipe,"resource closed"))}}
 /// Number of physical open resources on the current thread (aliases excluded).
 pub fn open_count()->usize{OPEN.with(Cell::get)}
 /// Live shared resource states on this thread, including closed handles.
 pub fn live_shared_states()->usize{SHARED.with(Cell::get)}
 pub fn live_shared_bytes()->usize{Self::live_shared_states().saturating_mul(std::mem::size_of::<SharedState>()+2*std::mem::size_of::<usize>())}
 /// Deduplicated logical shared-state bytes for the supplied handles only.
 pub fn shared_state_bytes(handles:&[Self])->usize{let mut seen=std::collections::HashSet::new();handles.iter().filter(|h|seen.insert(Rc::as_ptr(&h.0))).map(Self::logical_bytes).fold(0usize,usize::saturating_add)}
 pub fn aliases(&self,other:&Self)->bool{Rc::ptr_eq(&self.0,&other.0)}
 pub fn is_closed(&self)->bool{matches!(&*self.0.borrow(),ResourceState::Closed)}
 /// Logical shared state cost; excludes allocator and kernel overhead.
 pub(crate) fn logical_bytes(&self)->usize{std::mem::size_of::<SharedState>()+2*std::mem::size_of::<usize>()}
}
