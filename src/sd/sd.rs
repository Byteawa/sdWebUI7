
use tokio::{fs,process,};
use axum::{response,Json,debug_handler};

#[derive(Debug,)]
pub struct Sd{
    pub child:process::Child,
    pub port:u16,
}
