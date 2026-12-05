use serde::{Deserialize,Serialize};
use tokio::{process::{Child}};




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


#[derive(Debug,)]
pub struct Sd{
    pub child:Child,
    pub port:u16,
}




#[derive(Debug,Clone,serde::Deserialize,serde::Serialize)]
pub struct Runlist{
    pub dit:String,
    pub clip:String,
    pub vae:String,
    pub lora:Vec<String>,
    //vulkanid:u8,
}


#[derive(Debug,Clone)]
pub enum Sdtask{//这个是任务
    run(Runlist),
    isrun,
    stop,
    port,
    model,
    vulkanid,
    kill,
}



