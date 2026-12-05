use std::{io, sync::Arc,time::Duration};

use tokio::{process::{Child, Command}, sync::{Mutex, mpsc::{Sender, channel}}};


use crate::sd::tos::Tos;
use crate::sd::s_tpye::Sdtask;
use crate::sd::s_tpye::Sd;
use crate::sd::run::run;



pub async fn init() -> Tos{
    let (a,mut b) = channel::<Sdtask>(1);
    tokio::spawn(async move {
        let mut sd:Option<Sd> = None;
        loop{
            match b.recv().await{
                Some(s) => {
                    match s {
                        Sdtask::run(a) => {run(&mut sd, a).await;},
                        Sdtask::isrun => {},
                        Sdtask::port => {},
                        Sdtask::stop => {},
                        Sdtask::model => {},
                        Sdtask::kill => {},
                        Sdtask::vulkanid => {},
                    }
                }
                None => {break;}
            }
        }
    });

    Tos{z:Arc::new(Mutex::new(true)),a:a}

}
























