//! Live kernel TCP source. UDP still comes from the explicitly labeled poller.
use serde_json::{json,Value};
use symbiotd_common::network::*;
use crate::netevent::{self,Conn,Direction,Proto};
pub struct TcpCapture{probes:ebpf_probe::tcp::TcpProbes,ring:aya::maps::RingBuf<aya::maps::MapData>,pub lost:u64,pub read_failed:u64,include_loopback:bool}
impl TcpCapture{
 pub fn start(include_loopback:bool)->Result<Self,String>{let mut probes=ebpf_probe::tcp::load().map_err(|e|e.to_string())?;let ring=probes.take_events().map_err(|e|e.to_string())?;Ok(Self{probes,ring,lost:0,read_failed:0,include_loopback})}
 pub fn set_loopback(&mut self,enabled:bool){self.include_loopback=enabled;}
 pub fn poll(&mut self,now:&str)->Vec<Value>{let mut out=Vec::new();let mut count=0;while count<8192{let Some(item)=self.ring.next()else{break};count+=1;if item.len()!=std::mem::size_of::<TcpEvent>(){continue}let raw=unsafe{std::ptr::read_unaligned(item.as_ptr() as *const TcpEvent)};if let Some(event)=convert(&raw,now,self.include_loopback){out.push(event)}}
 if let Ok(stats)=self.probes.stats(){let lost=stats[NS_LOST as usize];if lost>self.lost{out.push(json!({"@timestamp":now,"event":{"kind":"event","category":"agent","type":"error","action":"capture_loss","outcome":"failure","module":"capture.network"},"symbiot":{"tags":["capture_loss"],"capture_method":"ebpf_tcp"},"error":{"message":"TCP capture ring buffer overflow","dropped":lost-self.lost}}));}self.lost=lost;self.read_failed=stats[NS_READ_FAILED as usize];}out}
}
fn text(bytes:&[u8])->String{String::from_utf8_lossy(bytes.split(|b|*b==0).next().unwrap_or_default()).into_owned()}
pub fn convert(raw:&TcpEvent,now:&str,include_loopback:bool)->Option<Value>{
 if ![2,10].contains(&raw.family)||![TCP_CONNECT,TCP_END,TCP_LISTEN].contains(&raw.kind)||raw.pid==0{return None}
 let direction=match raw.direction{1=>Direction::Outbound,2=>Direction::Inbound,_=>return None};
 let conn=Conn{pid:raw.pid,comm:text(&raw.comm),executable:None,saddr:netevent::addr_from_probe(raw.family,&raw.saddr),sport:raw.sport,daddr:netevent::addr_from_probe(raw.family,&raw.daddr),dport:raw.dport,proto:Proto::Tcp,direction};
 let dir=if raw.kind==TCP_LISTEN{if netevent::is_loopback(conn.saddr)&&!include_loopback{return None}direction}else{netevent::loopback_gate(&conn,include_loopback)?};
 let mut event=match raw.kind{TCP_CONNECT=>netevent::connection_event(&conn,dir,now),TCP_END=>netevent::end_event(&conn,raw.bytes_out,raw.bytes_in,raw.duration_ns/1_000_000,now),TCP_LISTEN=>netevent::listen_event(raw.pid,&conn.comm,None,conn.saddr,conn.sport,now),_=>return None};
 if raw.kind==TCP_END{event["event"]["duration"]=json!(raw.duration_ns);event["network"]["direction"]=json!(dir.as_str());}
 event["network"]["transport"]=json!("tcp");event["symbiot"]=json!({"capture_method":"ebpf_tcp","kernel_monotonic_ns":raw.ts_ns});event["user"]=json!({"id":raw.uid});
 let hz=unsafe{libc::sysconf(libc::_SC_CLK_TCK)}.max(1)as u64;let start_ms=raw.start_ticks.saturating_mul(1000)/hz;
 event["process"]["start_ms"]=json!(start_ms);event["process"]["identity_available"]=json!(true);
 // A PID could have ended and been reused before draining. Only enrich the
 // exact captured identity, never the replacement process's executable/hash.
 let identity=crate::identity::read(std::path::Path::new("/proc"),raw.pid);
 if identity["start_ms"].as_u64()==Some(start_ms){if let Some(fields)=identity.as_object(){for(key,value)in fields{event["process"][key]=value.clone();}}}
 Some(event)
}
#[cfg(test)]mod tests{
 use super::*;
 fn record()->TcpEvent{let mut r=TcpEvent{kind:TCP_CONNECT,pid:4_000_000,uid:1000,family:2,sport:50000,dport:443,direction:1,start_ticks:12345,..Default::default()};r.saddr[..4].copy_from_slice(&[192,0,2,1]);r.daddr[..4].copy_from_slice(&[203,0,113,8]);r.comm[..4].copy_from_slice(b"test");r}
 #[test]fn kernel_identity_and_totals_are_kept_without_inventing_an_executable(){let mut r=record();let start=convert(&r,"now",false).unwrap();assert_eq!(start["network"]["direction"],"outbound");assert_eq!(start["process"]["pid"],4_000_000);assert!(start["process"]["executable"].is_null());r.kind=TCP_END;r.bytes_out=123;r.bytes_in=456;r.duration_ns=123456789;let end=convert(&r,"now",false).unwrap();assert_eq!(end["network"]["bytes"],579);assert_eq!(end["event"]["duration"],123456789);}
 #[test]fn loopback_and_malformed_records_fail_closed(){let mut r=record();r.daddr[..4].copy_from_slice(&[127,0,0,1]);assert!(convert(&r,"now",false).is_none());assert_eq!(convert(&r,"now",true).unwrap()["network"]["direction"],"internal");r.family=99;assert!(convert(&r,"now",true).is_none());r.family=2;r.direction=0;assert!(convert(&r,"now",true).is_none());}
}

#[cfg(test)]mod live_tests{
 use super::*;use std::{io::{Read,Write},net::{TcpListener,TcpStream},time::{Duration,Instant}};
 #[test]#[ignore="requires live BPF/perfmon privileges on this PC; never count a skipped attachment"]
 fn actual_tcp_connect_accept_listen_close_and_bytes(){
  let mut source=TcpCapture::start(true).expect("real TCP probes must attach");
  let listener=TcpListener::bind("127.0.0.1:0").unwrap();let address=listener.local_addr().unwrap();
  let mut client=TcpStream::connect(address).unwrap();let(mut server,_)=listener.accept().unwrap();
  client.write_all(&[42u8;4096]).unwrap();server.read_exact(&mut [0u8;4096]).unwrap();server.write_all(&[7u8;1024]).unwrap();client.read_exact(&mut [0u8;1024]).unwrap();let client_port=client.local_addr().unwrap().port();drop(client);drop(server);drop(listener);
  let mut events=Vec::new();let started=Instant::now();while started.elapsed()<Duration::from_secs(3){events.extend(source.poll("2026-10-19T12:00:00Z"));if events.iter().any(|e|e["event"]["type"]=="end"&&e["source"]["port"]==client_port){break}std::thread::sleep(Duration::from_millis(5));}
  let find=|kind:&str,port:u16|events.iter().find(|e|e["event"]["type"]==kind&&e["source"]["port"]==port).expect("real socket event");
  assert_eq!(find("start",address.port())["process"]["pid"],std::process::id());
  let connect=find("connection",client_port);assert_eq!(connect["process"]["pid"],std::process::id());assert!(connect["process"]["identity_available"].as_bool().unwrap());
  assert!(events.iter().any(|e|e["event"]["type"]=="connection"&&e["source"]["port"]==address.port()&&e["process"]["pid"]==std::process::id()));
  let end=find("end",client_port);assert!(end["source"]["bytes"].as_u64().unwrap()>=4096);assert!(end["destination"]["bytes"].as_u64().unwrap()>=1024);assert!(end["event"]["duration"].as_u64().unwrap()>0);
 }
}
