use axum::{body::{Body, to_bytes}, http::{Request, StatusCode}};
use nabux_rustwire::{Component, router};
use serde_json::{Value, json};
use tower::ServiceExt;
#[derive(Default, Clone)]
struct Demo(u32);
impl Component for Demo {
    fn render(&self) -> String { format!("<p>{}</p>",self.0) }
    fn action(&mut self, name: &str, _: Value) -> Result<(),String> {
        match name { "increment" => {self.0+=1; Ok(())}, _=>Err("Unknown action".into()) }
    }
}
fn attr<'a>(html: &'a str, name: &str) -> &'a str {
    let marker = format!("{name}=\"");
    html.split_once(&marker).unwrap().1.split_once('"').unwrap().0
}
async fn call(app: &axum::Router, payload: Value) -> axum::response::Response {
    app.clone().oneshot(Request::post("/rustwire/update").header("content-type","application/json").body(Body::from(payload.to_string())).unwrap()).await.unwrap()
}
#[tokio::test]
async fn action_revision_and_token_checks() {
    let app=router::<Demo>();
    let res=app.clone().oneshot(Request::get("/").body(Body::empty()).unwrap()).await.unwrap();
    assert_eq!(res.status(),StatusCode::OK);
    let html=String::from_utf8(to_bytes(res.into_body(),65536).await.unwrap().to_vec()).unwrap();
    let mut payload=json!({"id":attr(&html,"data-rustwire"),"token":attr(&html,"data-token"),"revision":0,"action":"increment"});
    let res=call(&app,payload.clone()).await;
    assert_eq!(res.status(),StatusCode::OK);
    let result:Value=serde_json::from_slice(&to_bytes(res.into_body(),65536).await.unwrap()).unwrap();
    assert_eq!(result["html"],"<p>1</p>");
    assert_eq!(call(&app,payload.clone()).await.status(),StatusCode::CONFLICT);
    payload["revision"]=json!(1);
    payload["action"]=json!("not_allowed");
    assert_eq!(call(&app,payload.clone()).await.status(),StatusCode::UNPROCESSABLE_ENTITY);
    payload["action"]=json!("increment");
    payload["token"]=json!("00000000-0000-0000-0000-000000000000");
    assert_eq!(call(&app,payload).await.status(),StatusCode::FORBIDDEN);
}
