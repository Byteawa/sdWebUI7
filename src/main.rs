use tokio;
use axum;
use dirs;
use serde;
use serde_json;
use webbrowser;

mod sd;
mod ui;
pub use crate::ui::*;
mod prompt;

use axum::routing::{Router,get};




#[tokio::main]
async fn main(){
    let a = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("what");
    println!("port {}",a.local_addr().expect("what"));


    
    let _ = webbrowser::open(&format!("http:{}",a.local_addr().expect("what")));







    let s:Router<()> = Router::new()
        .route("/", get(index))
        .nest("/assetsapi", uiroute().await);



    axum::serve(a, s).await.expect("what");

}