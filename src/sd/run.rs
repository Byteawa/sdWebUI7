
use crate::sd::s_tpye::{Runlist};
use crate::sd::sd::Sd;

use std::io;
use tokio::{process::Command};
use std::time::Duration;




pub async fn run(sd: &mut Sd, Runlist: Runlist) -> Result<Sd,io::Error>{
    let mut b:Vec<String> = vec!["".to_string(),Runlist.dit,"".to_string(),Runlist.clip,"".to_string(),Runlist.vae,"--listen-ip".to_string(), "127.0.0.1".to_string()];
    for i in &Runlist.lora{
        b.push("".to_string());
        b.push(i.clone());
    }
    
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;//获取一个随机端口
    let port = listener.local_addr()?.port();//转到变量
    drop(listener); // 释放端口
    b.push("--listen-port".to_string());
    b.push(port.to_string());

    let mut a = Command::new("sd-server.exe")
        .args(&b)
        .spawn()?;
    tokio::time::sleep(Duration::from_millis(5000)).await;




    Ok(Sd { child: a, port:port })
}
