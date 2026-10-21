//! Resolve exact member offsets from this kernel's BTF, without private Aya APIs.
//! Spec format: https://docs.kernel.org/bpf/btf.html . No compiled kernel layouts.
use std::{collections::HashMap,io::Read};
#[derive(Clone,Debug)]struct Member{name:String,ty:u32,bits:u32,bitfield:bool}
#[derive(Clone,Debug)]struct Type{kind:u32,name:String,reference:u32,members:Vec<Member>}
pub struct Layout{types:Vec<Type>,named:HashMap<String,Vec<u32>>}
fn word(bytes:&[u8],at:usize)->Result<u32,String>{let b=bytes.get(at..at.checked_add(4).ok_or("BTF offset overflow")?).ok_or("truncated BTF word")?;Ok(u32::from_le_bytes(b.try_into().unwrap()))}
impl Layout{
 pub fn kernel()->Result<Self,String>{let mut bytes=Vec::new();std::fs::File::open("/sys/kernel/btf/vmlinux").map_err(|e|e.to_string())?.take(64*1024*1024+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;if bytes.len()>64*1024*1024{return Err("kernel BTF exceeds 64 MiB".into())}Self::parse(&bytes)}
 pub fn parse(bytes:&[u8])->Result<Self,String>{
  if bytes.get(..3)!=Some(&[0x9f,0xeb,1]){return Err("unsupported BTF magic, endianness or version".into())}
  let header=word(bytes,4)? as usize;if header<24{return Err("invalid BTF header length".into())}
  let type_start=header.checked_add(word(bytes,8)? as usize).ok_or("BTF offset overflow")?;let type_end=type_start.checked_add(word(bytes,12)? as usize).ok_or("BTF length overflow")?;
  let string_start=header.checked_add(word(bytes,16)? as usize).ok_or("BTF string offset overflow")?;let string_end=string_start.checked_add(word(bytes,20)? as usize).ok_or("BTF string length overflow")?;
  let strings=bytes.get(string_start..string_end).ok_or("truncated BTF strings")?;
  let types_bytes=bytes.get(type_start..type_end).ok_or("truncated BTF types")?;
  let name=|off:u32|->Result<String,String>{let rest=strings.get(off as usize..).ok_or("BTF string offset out of bounds")?;let end=rest.iter().position(|b|*b==0).ok_or("unterminated BTF string")?;String::from_utf8(rest[..end].to_vec()).map_err(|_|"invalid BTF name".into())};
  let mut types=vec![Type{kind:0,name:String::new(),reference:0,members:vec![]}];let mut named:HashMap<String,Vec<u32>>=HashMap::new();let mut at=0;
  while at<types_bytes.len(){
   let n=name(word(types_bytes,at)?)?;let info=word(types_bytes,at+4)?;let reference=word(types_bytes,at+8)?;let kind=(info>>24)&31;let count=(info&0xffff)as usize;let flagged=info>>31!=0;
   let extra=match kind{1=>4,2|7|8|9|10|11|12|16|18=>0,3=>12,4|5=>count.checked_mul(12).ok_or("BTF size overflow")?,6=>count*8,13=>count*8,14|17=>4,15|19=>count*12,_=>return Err(format!("unsupported BTF kind {kind}"))};
   let next=at.checked_add(12+extra).ok_or("BTF record overflow")?;if next>types_bytes.len(){return Err("truncated BTF record".into())}
   let mut members=Vec::new();if kind==4||kind==5{for i in 0..count{let m=at+12+i*12;let raw=word(types_bytes,m+8)?;members.push(Member{name:name(word(types_bytes,m)?)?,ty:word(types_bytes,m+4)?,bits:if flagged{raw&0xffffff}else{raw},bitfield:flagged&&raw>>24!=0});}}
   let id=types.len() as u32;if kind==4&&!n.is_empty(){named.entry(n.clone()).or_default().push(id);}
   types.push(Type{kind,name:n,reference,members});at=next;
  }
  Ok(Self{types,named})
 }
 pub fn field(&self,structure:&str,field:&str)->Result<u64,String>{
  let ids=self.named.get(structure).ok_or_else(||format!("BTF lacks struct {structure}"))?;
  let mut offsets=Vec::new();for id in ids{let bits=self.find(*id,field,0)?.ok_or_else(||format!("BTF lacks {structure}.{field}"))?;if bits%8!=0||bits/8>32768{return Err(format!("unaligned or oversized BTF offset {structure}.{field}"))}offsets.push(bits/8);}
  if offsets.iter().any(|value|Some(value)!=offsets.first()){return Err(format!("ambiguous BTF offset {structure}.{field}"))}Ok(offsets[0]as u64)
 }
 fn find(&self,id:u32,field:&str,depth:usize)->Result<Option<u32>,String>{
  if depth>16{return Err("BTF nesting exceeds limit".into())}let t=self.types.get(id as usize).ok_or("invalid BTF type reference")?;
  if matches!(t.kind,8|9|10|11|18){return self.find(t.reference,field,depth+1)}
  let mut found=None;for m in &t.members{let offset=if m.name==field{if m.bitfield{return Err(format!("{field} is a bitfield"))}Some(m.bits)}else if m.name.is_empty(){self.find(m.ty,field,depth+1)?.and_then(|v|m.bits.checked_add(v))}else{None};if let Some(v)=offset{if found.replace(v).is_some(){return Err(format!("ambiguous BTF field {field} in {}",t.name))}}}Ok(found)
 }
}
#[cfg(test)]mod tests{
 use super::*;
 fn fixture()->Vec<u8>{
  let strings=b"\0sock_common\0address\0";let mut types=Vec::new();
  for v in [1u32,(4<<24)|1,8,0,2,32,0,(5<<24)|1,4,13,0,0]{types.extend_from_slice(&v.to_le_bytes())}
  let mut b=vec![0x9f,0xeb,1,0];for v in [24u32,0,types.len() as u32,types.len() as u32,strings.len() as u32]{b.extend_from_slice(&v.to_le_bytes())}b.extend(types);b.extend(strings);b
 }
 #[test]fn nested_anonymous_union_offsets_are_resolved(){let layout=Layout::parse(&fixture()).unwrap();assert_eq!(layout.field("sock_common","address").unwrap(),4);assert!(layout.field("sock_common","missing").is_err());}
 #[test]fn malformed_metadata_never_panics_or_selects_guessed_offsets(){let b=fixture();for i in 0..b.len(){assert!(Layout::parse(&b[..i]).is_err());}let mut bad=b;bad[4..8].copy_from_slice(&u32::MAX.to_le_bytes());assert!(Layout::parse(&bad).is_err());}
 #[test]fn current_kernel_offsets_are_available_without_privileged_attachment(){let layout=Layout::kernel().unwrap();assert!(layout.field("sock_common","skc_family").is_ok());assert!(layout.field("task_struct","group_leader").is_ok());}
}
