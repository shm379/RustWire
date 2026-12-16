use nabux_rustwire::{Component, escape_html, router};
use serde_json::Value;
#[derive(Default, Clone)]
struct Counter { count: i64, name: String }
impl Component for Counter {
    fn render(&self) -> String {
        format!(r#"<section><h1>RustWire demo</h1><p>Count: <strong>{}</strong></p><button wire:click="increment">+</button><button wire:click="decrement">−</button><button wire:click="reset">Reset</button><p><label>Name <input wire:model.live="name" value="{}" maxlength="80"></label></p><p>Hello, {}</p><form wire:submit="reset"><button type="submit">Reset counter</button></form><p wire:loading hidden>Working…</p></section>"#,self.count,escape_html(&self.name),escape_html(&self.name))
    }
    fn action(&mut self, name: &str, _args: Value) -> Result<(), String> {
        self.count = match name { "increment" => self.count.saturating_add(1), "decrement" => self.count.saturating_sub(1), "reset" => 0, _ => return Err("Unknown action".into()) }; Ok(())
    }
    fn model(&mut self, name: &str, value: Value) -> Result<(), String> {
        if name != "name" { return Err("Unknown model".into()); }
        let s = value.as_str().ok_or("Name must be text")?;
        if s.chars().count() > 80 { return Err("Name is too long".into()); }
        self.name = s.into(); Ok(())
    }
}
#[tokio::main]
async fn main() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("RustWire: http://127.0.0.1:3000");
    axum::serve(listener,router::<Counter>()).await.unwrap();
}
