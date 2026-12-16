type Listener<E> = Box<dyn Fn(&E)+Send+Sync>;
pub struct Bus<E>{listeners:Vec<Listener<E>>}
impl<E> Default for Bus<E>{fn default()->Self{Self{listeners:Vec::new()}}}
impl<E> Bus<E>{pub fn subscribe(&mut self,f:impl Fn(&E)+Send+Sync+'static){self.listeners.push(Box::new(f));}pub fn publish(&self,e:&E){for f in &self.listeners{f(e);}}}
#[cfg(test)]mod tests{use super::*;use std::sync::{Arc,atomic::{AtomicUsize,Ordering}};#[test]fn dispatch(){let a=Arc::new(AtomicUsize::new(0));let b=a.clone();let mut bus=Bus::default();bus.subscribe(move |v:&usize|{b.fetch_add(*v,Ordering::SeqCst);});bus.publish(&3);assert_eq!(a.load(Ordering::SeqCst),3);}#[test]fn empty_bus(){Bus::<u32>::default().publish(&1);}}
