use axum::{self, Router,routing::get};
use crate::ui::mainui::{ehtml, index, indexcss, indexjs};


pub async fn uiroute() -> axum::Router<()>{
    let a:Router = axum::Router::new()
        .route("/index.js", get(indexjs))
        .route("/index.css", get(indexcss));
    a
}