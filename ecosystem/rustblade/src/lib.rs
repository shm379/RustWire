use std::collections::BTreeMap;
pub fn escape(s:&str)->String { s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;").replace('\'',"&#39;") }
/// Text substitutions only. Do not insert values into scripts, URLs or CSS.
pub fn render(template:&str, values:&BTreeMap<String,String>)->Result<String,String>{
 let mut out=String::new(); let mut rest=template;
 while let Some((head,tail))=rest.split_once("{{"){out.push_str(head); let (key,next)=tail.split_once("}}").ok_or("Unclosed placeholder")?;
 let value=values.get(key.trim()).ok_or_else(||format!("Missing variable: {}",key.trim()))?; out.push_str(&escape(value)); rest=next;}
 out.push_str(rest); Ok(out)
}
#[cfg(test)] mod tests{use super::*; #[test]fn escaped(){let v=BTreeMap::from([("x".into(),"<script>".into())]);assert_eq!(render("<p>{{ x }}</p>",&v).unwrap(),"<p>&lt;script&gt;</p>");}#[test]fn missing(){assert!(render("{{ x }}",&BTreeMap::new()).is_err());assert!(render("{{",&BTreeMap::new()).is_err());}}
