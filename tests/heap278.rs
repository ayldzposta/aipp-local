use aiplus::arena::{Arena,ArenaError};
#[test]fn stale(){let mut a=Arena::new(1).unwrap();let k=a.insert(1).unwrap();assert_eq!(a.remove(k),Ok(1));let n=a.insert(2).unwrap();assert_ne!(k,n);assert_eq!(a.get(k),Err(ArenaError::Invalid));assert_eq!(a.get(n),Ok(&2));}
#[test]fn foreign(){let mut a=Arena::new(2).unwrap();let b=Arena::<i32>::new(2).unwrap();let k=a.insert(1).unwrap();assert_eq!(b.get(k),Err(ArenaError::Invalid));}
#[test]fn pressure(){let mut a=Arena::new(1).unwrap();for i in 0..10000{let k=a.insert(i).unwrap();assert_eq!(a.insert(i),Err(ArenaError::Limit));assert_eq!(a.remove(k),Ok(i));assert_eq!(a.live(),0);}}
