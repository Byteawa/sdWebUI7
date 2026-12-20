use serde::{Deserialize,Serialize};
use tokio;



#[derive(Debug,Clone,Deserialize,Serialize)]
pub enum Okanderr {
    Oka,
    Error
}
#[derive(Debug,Clone,Deserialize,Serialize)]
pub struct Res{
    pub state:Okanderr,
    pub text:String,
}



#[derive(Debug,Clone,serde::Deserialize,serde::Serialize)]
pub struct Runlist{
    pub dit:String,
    pub clip:String,
    pub vae:String,
    pub lora:Vec<String>,
    //vulkanid:u8,
}




