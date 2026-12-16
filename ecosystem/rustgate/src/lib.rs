use std::collections::{BTreeMap,BTreeSet};
#[derive(Default)]pub struct Gate{grants:BTreeMap<String,BTreeSet<String>>}
impl Gate{pub fn grant(&mut self,role:&str,action:&str){self.grants.entry(role.into()).or_default().insert(action.into());}pub fn allows(&self,actor_tenant:&str,resource_tenant:&str,roles:&[&str],action:&str)->bool{!actor_tenant.is_empty()&&actor_tenant==resource_tenant&&roles.iter().any(|r|self.grants.get(*r).is_some_and(|a|a.contains(action)))}}
#[cfg(test)]mod tests{use super::*;#[test]fn tenant(){let mut g=Gate::default();g.grant("editor","update");assert!(g.allows("a","a",&["editor"],"update"));assert!(!g.allows("a","b",&["editor"],"update"));}#[test]fn deny(){assert!(!Gate::default().allows("a","a",&["admin"],"delete"));}}
