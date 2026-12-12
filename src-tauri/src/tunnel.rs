use crate::{err, Ssh};
use ssh2::{CheckResult, KnownHostFileKind, Session};
use std::{io::{Read,Write,ErrorKind},net::{TcpListener,TcpStream,ToSocketAddrs},path::Path,sync::{Arc,atomic::{AtomicBool,Ordering},mpsc},thread,time::Duration};

pub struct Tunnel { pub port:u16, stop:Arc<AtomicBool> }
impl Drop for Tunnel { fn drop(&mut self){ self.stop.store(true,Ordering::Relaxed); } }

pub async fn open(cfg:Ssh, secret:String, target:String, port:u16)->Result<Tunnel,String>{
    tokio::task::spawn_blocking(move || {
        let listener=TcpListener::bind(("127.0.0.1",0)).map_err(err)?;
        listener.set_nonblocking(true).map_err(err)?;
        let local=listener.local_addr().map_err(err)?.port();
        let stop=Arc::new(AtomicBool::new(false));
        let flag=stop.clone();
        let (tx,rx)=mpsc::sync_channel(1);
        thread::spawn(move || {
            let result=(||->Result<(),String>{
                let addr=(cfg.host.as_str(),cfg.port).to_socket_addrs().map_err(err)?.next().ok_or("Servidor SSH no encontrado")?;
                let tcp=TcpStream::connect_timeout(&addr,Duration::from_secs(10)).map_err(err)?;
                let mut sess=Session::new().map_err(err)?;
                sess.set_tcp_stream(tcp);sess.set_timeout(10000);sess.handshake().map_err(err)?;
                let mut known=sess.known_hosts().map_err(err)?;
                if cfg.known_hosts.is_empty(){return Err("Indica un archivo known_hosts verificado".into());}
                known.read_file(Path::new(&cfg.known_hosts),KnownHostFileKind::OpenSSH).map_err(err)?;
                let (key,_)=sess.host_key().ok_or("SSH sin clave de servidor")?;
                if !matches!(known.check_port(&cfg.host, cfg.port, key), CheckResult::Match){return Err("Clave SSH desconocida o distinta; verifica known_hosts fuera de Dabase".into());}
                match cfg.auth.as_str(){
                    "key"=>sess.userauth_pubkey_file(&cfg.user,None,Path::new(&cfg.key_path),if secret.is_empty(){None}else{Some(&secret)}).map_err(err)?,
                    "agent"=>sess.userauth_agent(&cfg.user).map_err(err)?,
                    "password"=>sess.userauth_password(&cfg.user,&secret).map_err(err)?,
                    _=>return Err("Autenticación SSH no válida".into())
                }
                if !sess.authenticated(){return Err("SSH no autenticado".into());}
                let mut channel=sess.channel_direct_tcpip(&target,port,None).map_err(err)?;
                tx.send(Ok(())).map_err(err)?;
                let mut socket=loop {
                    if flag.load(Ordering::Relaxed){return Ok(());}
                    match listener.accept(){Ok((s,_))=>break s,Err(e) if e.kind()==ErrorKind::WouldBlock=>thread::sleep(Duration::from_millis(10)),Err(e)=>return Err(err(e))}
                };
                socket.set_nonblocking(true).map_err(err)?;
                sess.set_blocking(false);
                let mut to_remote=Vec::new();let mut to_local=Vec::new();let mut buffer=[0u8;16384];
                loop {
                    if flag.load(Ordering::Relaxed){break;}
                    if to_remote.is_empty(){match socket.read(&mut buffer){Ok(0)=>break,Ok(n)=>to_remote.extend_from_slice(&buffer[..n]),Err(e) if e.kind()==ErrorKind::WouldBlock=>{},Err(e)=>return Err(err(e))}}
                    if !to_remote.is_empty(){match channel.write(&to_remote){Ok(n)=>{to_remote.drain(..n);},Err(e) if e.kind()==ErrorKind::WouldBlock=>{},Err(e)=>return Err(err(e))}}
                    if to_local.is_empty(){match channel.read(&mut buffer){Ok(0) if channel.eof()=>break,Ok(n)=>to_local.extend_from_slice(&buffer[..n]),Err(e) if e.kind()==ErrorKind::WouldBlock=>{},Err(e)=>return Err(err(e))}}
                    if !to_local.is_empty(){match socket.write(&to_local){Ok(n)=>{to_local.drain(..n);},Err(e) if e.kind()==ErrorKind::WouldBlock=>{},Err(e)=>return Err(err(e))}}
                    thread::sleep(Duration::from_millis(2));
                }
                Ok(())
            })();
            if let Err(e)=result {let _=tx.try_send(Err(e));}
        });
        let tunnel=Tunnel{port:local,stop};
        rx.recv_timeout(Duration::from_secs(35)).map_err(err)??;
        Ok(tunnel)
    }).await.map_err(err)?
}
