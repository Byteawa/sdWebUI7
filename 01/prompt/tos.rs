use std::sync::Arc;
use tokio::{sync::{Mutex,mpsc::{channel,Sender}}};
use std::io;
use crate::sd::s_tpye::{Okanderr,Okanderr::{Oka,Error}, Res, Sdtask,Runlist};


#[derive(Debug,Clone,)]
pub struct Tos{//最终的发送端
    pub z:Arc<Mutex<bool>>,//为true时可以发送，false时不行（或者没法立即开锁
    pub a:Sender<Sdtask>
}

//启动
impl Tos {
    pub async fn run(&mut self, a: Runlist) -> Res{
        let (r,t) = channel::<Option<io::Error>>(1);
        match self.z.try_lock() {
            Ok(o) => {
                if *o{
                    if let Err(e) =  self.a.try_send(Sdtask::run(a)){
                        return Res { state: Error, text: format!("ERROR{:?}",e)}
                    }else {
                        return Res { state: Oka, text: "发送成功".to_string() }
                    }
                    //return Res { state: Error, text: "".to_string() }
                }else{
                    return Res { state: Error, text: "暂时无法发送".to_string() }
                }
            }
            Err(e) => {return Res { state: Error, text: format!("ERROR{}",e) }}
        }
    }
}

