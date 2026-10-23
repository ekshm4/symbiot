//! Independent TCP attachment: a network failure never disables process capture.
use aya::{Ebpf,maps::{Array,MapData,PerCpuArray,RingBuf},programs::KProbe};
use symbiotd_common::network::*;
use crate::{btf_offsets::Layout,ProbeError,OBJECT};
pub struct TcpProbes{pub ebpf:Ebpf}
pub fn load()->Result<TcpProbes,ProbeError>{
 let layout=Layout::kernel().map_err(ProbeError::Ebpf)?;
 // All socket variants used here embed struct sock at byte zero. Verify the
 // complete chain against host BTF rather than relying on the C convention.
 for(structure,field)in [("tcp_sock","inet_conn"),("inet_connection_sock","icsk_inet"),("inet_sock","sk"),("sock","__sk_common")]{if layout.field(structure,field).map_err(ProbeError::Ebpf)?!=0{return Err(ProbeError::Ebpf(format!("unsupported embedded socket layout {structure}.{field}")))}}
 let wanted=[(NC_FAMILY,"sock_common","skc_family"),(NC_SADDR4,"sock_common","skc_rcv_saddr"),(NC_DADDR4,"sock_common","skc_daddr"),(NC_SPORT,"sock_common","skc_num"),(NC_DPORT,"sock_common","skc_dport"),(NC_SADDR6,"sock_common","skc_v6_rcv_saddr"),(NC_DADDR6,"sock_common","skc_v6_daddr"),(NC_BYTES_SENT,"tcp_sock","bytes_sent"),(NC_BYTES_RECEIVED,"tcp_sock","bytes_received"),(NC_GROUP_LEADER,"task_struct","group_leader"),(NC_START_BOOT,"task_struct","start_boottime"),(NC_SOCKET_SK,"socket","sk")];
 let mut offsets=Vec::new();for(slot,structure,field)in wanted{offsets.push((slot,layout.field(structure,field).map_err(ProbeError::Ebpf)?));}
 extern "C"{fn sysconf(name:i32)->i64;}let hz=unsafe{sysconf(2)};if !(1..=10000).contains(&hz){return Err(ProbeError::Ebpf("cannot resolve host clock tick rate".into()))}offsets.push((NC_HZ,hz as u64));
 let mut ebpf=Ebpf::load(OBJECT)?;
 {let mut cfg:Array<&mut MapData,u64>=Array::try_from(ebpf.map_mut("NET_CFG").ok_or_else(||ProbeError::Ebpf("missing NET_CFG map".into()))?).map_err(|e|ProbeError::Ebpf(e.to_string()))?;for(slot,value)in offsets{cfg.set(slot,value,0).map_err(|e|ProbeError::Ebpf(e.to_string()))?;}}
 for(program,function)in [("net_tcp_v4_enter","tcp_v4_connect"),("net_tcp_v4_exit","tcp_v4_connect"),("net_tcp_v6_enter","tcp_v6_connect"),("net_tcp_v6_exit","tcp_v6_connect"),("net_tcp_accept","inet_csk_accept"),("net_tcp_state","tcp_set_state"),("net_listen_enter","inet_listen"),("net_listen_exit","inet_listen")]{let p:&mut KProbe=ebpf.program_mut(program).ok_or_else(||ProbeError::Ebpf(format!("missing {program}")))?.try_into().map_err(|e:aya::programs::ProgramError|ProbeError::Ebpf(e.to_string()))?;p.load()?;p.attach(function,0)?;}
 Ok(TcpProbes{ebpf})
}
impl TcpProbes{
 pub fn take_events(&mut self)->Result<RingBuf<MapData>,ProbeError>{RingBuf::try_from(self.ebpf.take_map("NET_EVENTS").ok_or_else(||ProbeError::Ebpf("missing NET_EVENTS map".into()))?).map_err(|e|ProbeError::Ebpf(e.to_string()))}
 pub fn stats(&mut self)->Result<Vec<u64>,ProbeError>{let array:PerCpuArray<&mut MapData,u64>=PerCpuArray::try_from(self.ebpf.map_mut("NET_STATS").ok_or_else(||ProbeError::Ebpf("missing NET_STATS map".into()))?).map_err(|e|ProbeError::Ebpf(e.to_string()))?;(0..N_NET_STATS).map(|slot|array.get(&slot,0).map(|values|values.iter().sum()).map_err(|e|ProbeError::Ebpf(e.to_string()))).collect()}
}
