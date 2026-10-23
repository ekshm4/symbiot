//! Select real TCP probes when available, with an explicit polling fallback.
use serde_json::{json,Value};
use std::time::{Duration,Instant};
use crate::netsource::NetSource;
pub struct NetworkCapture{
 poller:NetSource,last_poll:Option<Instant>,enabled:bool,fallback:String,
 #[cfg(feature="ebpf")]tcp:Option<crate::tcp_capture::TcpCapture>,
}
impl NetworkCapture{
 pub fn start(enabled:bool,include_loopback:bool)->Self{
  #[cfg(feature="ebpf")]let(tcp,fallback)=if enabled{match crate::tcp_capture::TcpCapture::start(include_loopback){Ok(t)=>(Some(t),String::new()),Err(e)=>(None,e)}}else{(None,String::new())};
  #[cfg(not(feature="ebpf"))]let fallback="This Agent was built without eBPF support".to_owned();
  Self{poller:NetSource::new("/proc",include_loopback),last_poll:None,enabled,fallback,#[cfg(feature="ebpf")]tcp}
 }
 pub fn kernel_active(&self)->bool{#[cfg(feature="ebpf")]{self.tcp.is_some()}#[cfg(not(feature="ebpf"))]{false}}
 pub fn reconfigure(&mut self,enabled:bool,include_loopback:bool){if enabled!=self.enabled{*self=Self::start(enabled,include_loopback);return}self.poller.set_include_loopback(include_loopback);#[cfg(feature="ebpf")]if let Some(tcp)=self.tcp.as_mut(){tcp.set_loopback(include_loopback);}}
 pub fn poll(&mut self,now:&str)->Vec<Value>{
  if !self.enabled{return vec![]}
  let kernel=self.kernel_active();let mut out=Vec::new();
  #[cfg(feature="ebpf")]if let Some(tcp)=self.tcp.as_mut(){out.extend(tcp.poll(now));}
  if self.last_poll.is_none_or(|t|t.elapsed()>=Duration::from_millis(250)){self.last_poll=Some(Instant::now());for e in self.poller.poll(now){if !kernel||e["network"]["transport"]=="udp"{out.push(e)}}}
  out
 }
 pub fn status(&self)->Value{
  let mut status=json!({"id":"capture.network","enabled":self.enabled,"health":if self.enabled{"degraded"}else{"disabled"},"tcp_source":if self.kernel_active(){"ebpf_tcp"}else if self.enabled{"proc_poll"}else{"disabled"},"udp_source":if self.enabled{"proc_poll"}else{"disabled"},"note":if !self.enabled{"Network capture is disabled".to_owned()}else if self.kernel_active(){"Kernel TCP lifecycle probes attached. UDP remains /proc polling and can miss short-lived or unconnected flows. Existing TCP sockets from before attachment are not reconstructed.".into()}else{format!("TCP/UDP socket polling; short-lived flows, byte counts and some UDP destinations are unavailable. TCP kernel source unavailable: {}",self.fallback)}});
  #[cfg(feature="ebpf")]if let Some(tcp)=self.tcp.as_ref(){status["lost_samples"]=json!(tcp.lost);status["read_failures"]=json!(tcp.read_failed);}
  status
 }
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn disabling_capture_never_emits_or_claims_kernel_attachment(){let mut capture=NetworkCapture::start(false,false);assert_eq!(capture.status()["tcp_source"],"disabled");assert!(!capture.kernel_active());assert!(capture.poll("now").is_empty());}
}
