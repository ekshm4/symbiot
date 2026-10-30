//! TCP lifecycle probes. Socket and task layouts are supplied from host BTF.
use aya_ebpf::{helpers::{bpf_get_current_comm,bpf_get_current_pid_tgid,bpf_get_current_uid_gid,bpf_get_current_task,bpf_ktime_get_ns,bpf_probe_read_kernel},macros::{map,kprobe,kretprobe},maps::{Array,LruHashMap,PerCpuArray,RingBuf},programs::{ProbeContext,RetProbeContext}};
use symbiotd_common::network::*;
#[map]static NET_EVENTS:RingBuf=RingBuf::with_byte_size(1<<22,0);
#[map]static NET_CFG:Array<u64>=Array::with_max_entries(N_NET_CFG,0);
#[map]static NET_STATS:PerCpuArray<u64>=PerCpuArray::with_max_entries(N_NET_STATS,0);
#[map]static NET_SCRATCH:PerCpuArray<TcpEvent>=PerCpuArray::with_max_entries(1,0);
#[map]static TCP_PENDING:LruHashMap<u64,u64>=LruHashMap::with_max_entries(8192,0);
#[map]static TCP_LISTEN_PENDING:LruHashMap<u64,u64>=LruHashMap::with_max_entries(8192,0);
#[map]static TCP_OWNERS:LruHashMap<u64,TcpOwner>=LruHashMap::with_max_entries(65536,0);
#[inline(always)]fn bump(slot:u32){if let Some(v)=NET_STATS.get_ptr_mut(slot){unsafe{*v+=1;}}}
#[inline(always)]fn off(slot:u32)->Result<usize,i64>{let v=NET_CFG.get(slot).copied().ok_or(-1i64)?;if v>32768{return Err(-1)}Ok(v as usize)}
#[inline(always)]unsafe fn field<T:Copy>(base:u64,slot:u32)->Result<T,i64>{bpf_probe_read_kernel((base as *const u8).add(off(slot)?) as *const T)}
#[inline(always)]fn owner(direction:u16)->Result<TcpOwner,i64>{
 let task=unsafe{bpf_get_current_task()};let leader:u64=unsafe{field(task,NC_GROUP_LEADER)}?;let boot:u64=unsafe{field(leader,NC_START_BOOT)}?;
 let hz=NET_CFG.get(NC_HZ).copied().unwrap_or(100);if hz==0||hz>10000{return Err(-1)}
 Ok(TcpOwner{pid:(bpf_get_current_pid_tgid()>>32)as u32,uid:bpf_get_current_uid_gid()as u32,start_ticks:boot/(1_000_000_000/hz),since_ns:unsafe{bpf_ktime_get_ns()},comm:bpf_get_current_comm().unwrap_or([0;16]),direction,_pad:[0;6]})
}
#[inline(always)]fn emit(sk:u64,kind:u32,o:&TcpOwner)->Result<(),i64>{
 let ptr=NET_SCRATCH.get_ptr_mut(0).ok_or(-1i64)?;let e=unsafe{&mut *ptr};*e=TcpEvent::default();
 e.kind=kind;e.pid=o.pid;e.uid=o.uid;e.start_ticks=o.start_ticks;e.comm=o.comm;e.direction=o.direction;e.ts_ns=unsafe{bpf_ktime_get_ns()};
 e.family=unsafe{field(sk,NC_FAMILY)}?;e.sport=unsafe{field(sk,NC_SPORT)}?;let peer:u16=unsafe{field(sk,NC_DPORT)}?;e.dport=u16::from_be(peer);
 if e.family==2{let local:[u8;4]=unsafe{field(sk,NC_SADDR4)}?;let remote:[u8;4]=unsafe{field(sk,NC_DADDR4)}?;e.saddr[..4].copy_from_slice(&local);e.daddr[..4].copy_from_slice(&remote);}else if e.family==10{e.saddr=unsafe{field(sk,NC_SADDR6)}?;e.daddr=unsafe{field(sk,NC_DADDR6)}?;}else{return Ok(())}
 if kind==TCP_END{e.duration_ns=e.ts_ns.saturating_sub(o.since_ns);e.bytes_out=unsafe{field(sk,NC_BYTES_SENT)}?;e.bytes_in=unsafe{field(sk,NC_BYTES_RECEIVED)}?;}
 if let Some(mut slot)=NET_EVENTS.reserve::<TcpEvent>(0){slot.write(*e);slot.submit(0);bump(NS_EMITTED);}else{bump(NS_LOST);}Ok(())
}
#[inline(always)]fn enter_connect(ctx:ProbeContext)->u32{if let Some(sk)=ctx.arg::<u64>(0){let _=TCP_PENDING.insert(&bpf_get_current_pid_tgid(),&sk,0);}0}
#[inline(always)]fn exit_connect(ctx:RetProbeContext)->u32{
 let tid=bpf_get_current_pid_tgid();let Some(sk)=(unsafe{TCP_PENDING.get(&tid)}).copied()else{return 0};let _=TCP_PENDING.remove(&tid);
 let Some(ret)=ctx.ret::<i32>()else{return 0};if ret!=0{return 0}
 match owner(1){Ok(o)=>{if TCP_OWNERS.insert(&sk,&o,0).is_err()||emit(sk,TCP_CONNECT,&o).is_err(){bump(NS_READ_FAILED)}},Err(_)=>bump(NS_READ_FAILED)}0
}
#[kprobe]pub fn net_tcp_v4_enter(ctx:ProbeContext)->u32{enter_connect(ctx)}
#[kretprobe]pub fn net_tcp_v4_exit(ctx:RetProbeContext)->u32{exit_connect(ctx)}
#[kprobe]pub fn net_tcp_v6_enter(ctx:ProbeContext)->u32{enter_connect(ctx)}
#[kretprobe]pub fn net_tcp_v6_exit(ctx:RetProbeContext)->u32{exit_connect(ctx)}
#[kretprobe]pub fn net_tcp_accept(ctx:RetProbeContext)->u32{
 let Some(sk)=ctx.ret::<u64>()else{return 0};if sk==0||sk>=u64::MAX-4095{return 0}
 match owner(2){Ok(o)=>{if TCP_OWNERS.insert(&sk,&o,0).is_err()||emit(sk,TCP_CONNECT,&o).is_err(){bump(NS_READ_FAILED)}},Err(_)=>bump(NS_READ_FAILED)}0
}
#[kprobe]pub fn net_tcp_state(ctx:ProbeContext)->u32{
 let Some(sk)=ctx.arg::<u64>(0)else{return 0};let Some(state)=ctx.arg::<i32>(1)else{return 0};
 if state==7{if let Some(o)=(unsafe{TCP_OWNERS.get(&sk)}).copied(){if emit(sk,TCP_END,&o).is_err(){bump(NS_READ_FAILED)}let _=TCP_OWNERS.remove(&sk);}}
 0
}

#[kprobe]pub fn net_listen_enter(ctx:ProbeContext)->u32{
 if let Some(socket)=ctx.arg::<u64>(0){if let Ok(sk)=unsafe{field::<u64>(socket,NC_SOCKET_SK)}{let _=TCP_LISTEN_PENDING.insert(&bpf_get_current_pid_tgid(),&sk,0);}}0
}
#[kretprobe]pub fn net_listen_exit(ctx:RetProbeContext)->u32{
 let tid=bpf_get_current_pid_tgid();let Some(sk)=(unsafe{TCP_LISTEN_PENDING.get(&tid)}).copied()else{return 0};let _=TCP_LISTEN_PENDING.remove(&tid);
 if ctx.ret::<i32>()!=Some(0){return 0}match owner(2){Ok(o)=>{if emit(sk,TCP_LISTEN,&o).is_err(){bump(NS_READ_FAILED)}},Err(_)=>bump(NS_READ_FAILED)}0
}
