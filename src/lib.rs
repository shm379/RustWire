//! Experimental HTML-first UI runtime. Local demo only.
use axum::{extract::{DefaultBodyLimit, State}, http::{header, StatusCode}, response::{Html, IntoResponse, Response}, routing::{get, post}, Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::HashMap, sync::{Arc, Mutex}, time::{Duration, Instant}};
use uuid::Uuid;

pub trait Component: Default + Clone + Send + 'static {
    fn render(&self) -> String;
    fn action(&mut self, name: &str, args: Value) -> Result<(), String>;
    fn model(&mut self, _name: &str, _value: Value) -> Result<(), String> {
        Err("Unknown model".into())
    }
}

pub fn escape_html(value: &str) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
        .replace('"', "&quot;").replace('\'', "&#39;")
}
struct Instance<C> { component: C, token: Uuid, revision: u64, touched: Instant }
struct Store<C>(Arc<Mutex<HashMap<Uuid, Instance<C>>>>);
impl<C> Clone for Store<C> { fn clone(&self) -> Self { Self(self.0.clone()) } }
const TTL: Duration = Duration::from_secs(1800);
const MAX_INSTANCES: usize = 1024;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Update { id: Uuid, token: Uuid, revision: u64, #[serde(default)] models: HashMap<String, Value>, action: Option<String>, #[serde(default)] args: Value }
#[derive(Serialize)]
struct Patch { html: String, revision: u64 }
fn error(status: StatusCode, message: impl Into<String>) -> Response {
    (status, Json(serde_json::json!({"error":message.into()}))).into_response()
}
/// Local demo router; real applications require authentication and tenant authorization.
pub fn router<C: Component>() -> Router {
    Router::new().route("/", get(mount::<C>))
        .route("/rustwire/update", post(update::<C>))
        .route("/rustwire/runtime.js", get(runtime))
        .layer(DefaultBodyLimit::max(32 * 1024))
        .with_state(Store(Arc::new(Mutex::new(HashMap::new()))))
}
async fn runtime() -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "text/javascript; charset=utf-8")], include_str!("../web/runtime.js"))
}
async fn mount<C: Component>(State(store): State<Store<C>>) -> Response {
    let mut instances = match store.0.lock() { Ok(v) => v, Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR,"Store unavailable") };
    instances.retain(|_, v| v.touched.elapsed() < TTL);
    if instances.len() >= MAX_INSTANCES { return error(StatusCode::SERVICE_UNAVAILABLE,"Instance capacity reached"); }
    let id = Uuid::new_v4(); let token = Uuid::new_v4(); let component = C::default();
    let html = component.render();
    instances.insert(id, Instance { component, token, revision: 0, touched: Instant::now() });
    let page = format!(r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>RustWire</title></head><body><main data-rustwire="{}" data-token="{}" data-revision="0"><div data-wire-content>{}</div><p data-wire-error role="alert" hidden></p></main><script type="module" src="/rustwire/runtime.js"></script></body></html>"#,id,token,html);
    ([(header::CACHE_CONTROL,"no-store"), (header::HeaderName::from_static("referrer-policy"), "no-referrer"), (header::HeaderName::from_static("content-security-policy"), "default-src 'self'; script-src 'self'; style-src 'self'; base-uri 'none'; frame-ancestors 'none'; form-action 'self'")], Html(page)).into_response()
}
async fn update<C: Component>(State(store): State<Store<C>>, Json(req): Json<Update>) -> Response {
    let mut instances = match store.0.lock() { Ok(v) => v, Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR,"Store unavailable") };
    instances.retain(|_, v| v.touched.elapsed() < TTL);
    let Some(instance) = instances.get_mut(&req.id) else { return error(StatusCode::NOT_FOUND,"Component expired; reload the page"); };
    if instance.token != req.token { return error(StatusCode::FORBIDDEN,"Invalid component token"); }
    if instance.revision != req.revision { return error(StatusCode::CONFLICT,"Stale revision; reload the page"); }
    if req.models.len() > 32 { return error(StatusCode::BAD_REQUEST,"Too many model updates"); }
    let mut next = instance.component.clone();
    for (name,value) in req.models { if let Err(e) = next.model(&name,value) { return error(StatusCode::UNPROCESSABLE_ENTITY,e); } }
    if let Some(action) = req.action { if let Err(e) = next.action(&action,req.args) { return error(StatusCode::UNPROCESSABLE_ENTITY,e); } }
    let html = next.render();
    instance.component = next; instance.revision += 1; instance.touched = Instant::now();
    ([(header::CACHE_CONTROL,"no-store")], Json(Patch {html,revision:instance.revision})).into_response()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn escape_untrusted_html() { assert_eq!(escape_html("<a x='\"'>&"), "&lt;a x=&#39;&quot;&#39;&gt;&amp;"); }
}
