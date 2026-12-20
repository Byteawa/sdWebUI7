
use tokio::{fs,process,};


#[derive(Debug,)]
pub struct Sd{
    pub child:process::Child,
    pub port:u16,
}
