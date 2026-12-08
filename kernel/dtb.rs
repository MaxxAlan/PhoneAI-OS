// SPDX-License-Identifier: CC0-1.0
use crate::memory::Range;
const MAGIC: u32 = 0xd00dfeed;
const MAX_RANGES: usize = 32;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error { Header, Bounds, Structure, Cells, Capacity, Unsupported, MissingMemory }
#[derive(Debug)]
pub struct BootMemory {
    pub ram: [Range; MAX_RANGES], pub ram_count: usize,
    pub reserved: [Range; MAX_RANGES], pub reserved_count: usize,
}
impl BootMemory {
    fn new() -> Self { Self { ram: [Range::EMPTY; MAX_RANGES], ram_count:0,
        reserved:[Range::EMPTY; MAX_RANGES], reserved_count:0 } }
    fn add(&mut self, reserved: bool, r: Range) -> Result<(),Error> {
        let (arr,n)=if reserved { (&mut self.reserved,&mut self.reserved_count) }
            else { (&mut self.ram,&mut self.ram_count) };
        if *n==arr.len() { return Err(Error::Capacity); }
        arr[*n]=r; *n+=1; Ok(())
    }
}
fn be32(b:&[u8],i:usize)->Result<u32,Error>{
    let e=i.checked_add(4).ok_or(Error::Bounds)?;
    let a=b.get(i..e).ok_or(Error::Bounds)?;
    Ok(u32::from_be_bytes([a[0],a[1],a[2],a[3]]))
}
fn be64(b:&[u8],i:usize)->Result<u64,Error>{
    Ok(((be32(b,i)? as u64)<<32)|be32(b,i.checked_add(4).ok_or(Error::Bounds)?)? as u64)
}
fn span(b:&[u8],o:usize,n:usize)->Result<&[u8],Error>{
    b.get(o..o.checked_add(n).ok_or(Error::Bounds)?).ok_or(Error::Bounds)
}
fn cstr(b:&[u8],i:usize)->Result<&[u8],Error>{
    let rest=b.get(i..).ok_or(Error::Bounds)?;
    let n=rest.iter().position(|v|*v==0).ok_or(Error::Structure)?;
    Ok(&rest[..n])
}
fn aligned(i:usize)->Result<usize,Error>{ Ok(i.checked_add(3).ok_or(Error::Bounds)? & !3) }
fn cells(b:&[u8],o:usize,n:u32)->Result<u64,Error>{
    match n {1=>Ok(be32(b,o)? as u64),2=>be64(b,o),_=>Err(Error::Cells)}
}
fn regs(out:&mut BootMemory,reserved:bool,b:&[u8],a:u32,s:u32)->Result<(),Error>{
    if !(1..=2).contains(&a)||!(1..=2).contains(&s){return Err(Error::Cells);}
    let stride=((a+s)*4) as usize;
    if b.is_empty()||b.len()%stride!=0{return Err(Error::Structure);}
    for i in (0..b.len()).step_by(stride){
        let base=cells(b,i,a)?;
        let size=cells(b,i+(a*4) as usize,s)?;
        let r=Range::from_size(base,size).ok_or(Error::Bounds)?;
        out.add(reserved,r)?;
    }
    Ok(())
}
#[derive(Clone,Copy)]
struct Node<'a>{ memory:bool, reserved_root:bool, reserved_child:bool, disabled:bool,
    reg:Option<&'a [u8]>, a:u32,s:u32,ranges_empty:bool }
impl Node<'_>{
    const EMPTY:Self=Self{memory:false,reserved_root:false,reserved_child:false,disabled:false,
        reg:None,a:2,s:1,ranges_empty:false};
}
pub fn total_size(header:&[u8])->Result<usize,Error>{
    if be32(header,0)?!=MAGIC{return Err(Error::Header);}
    let n=be32(header,4)? as usize;
    if n<40||n>2*1024*1024{return Err(Error::Header);}
    Ok(n)
}
/// Bounded FDT v17 reader for memory and static reservations on the initial board.
/// Unsupported reservation forms fail closed; this is not a general device-tree API.
pub fn parse(input:&[u8])->Result<BootMemory,Error>{
    let total=total_size(input)?;
    let b=span(input,0,total)?;
    let so=be32(b,8)? as usize;
    let to=be32(b,12)? as usize;
    let ro=be32(b,16)? as usize;
    let version=be32(b,20)?;
    let last=be32(b,24)?;
    let tn=be32(b,32)? as usize;
    let sn=be32(b,36)? as usize;
    if version<17||last>17||so<40||to<40||ro<40||so%4!=0||ro%8!=0{return Err(Error::Header);}
    let st=span(b,so,sn)?;
    let strings=span(b,to,tn)?;
    let se=so+sn; let te=to+tn;
    if so<te&&to<se || ro>=so.min(to) {return Err(Error::Bounds);}
    let mut out=BootMemory::new();
    let mut r=ro;
    loop{
        if r.checked_add(16).ok_or(Error::Bounds)?>so.min(to){return Err(Error::Bounds);}
        let a=be64(b,r)?; let n=be64(b,r+8)?; r+=16;
        if a==0&&n==0{break;}
        out.add(true,Range::from_size(a,n).ok_or(Error::Bounds)?)?;
    }
    let mut nodes=[Node::EMPTY;32];
    let mut depth=0usize; let mut i=0usize; let mut root_seen=false;
    loop{
        let token=be32(st,i)?; i+=4;
        match token{
            1=>{
                if depth==nodes.len(){return Err(Error::Capacity);}
                let name=cstr(st,i)?;
                i=aligned(i.checked_add(name.len()+1).ok_or(Error::Bounds)?)?;
                let mut node=Node::EMPTY;
                if depth==0{
                    if root_seen||!name.is_empty(){return Err(Error::Structure);}
                    root_seen=true;
                }else if depth==1{
                    node.memory=name==b"memory"||name.starts_with(b"memory@");
                    node.reserved_root=name==b"reserved-memory";
                }else if depth==2&&nodes[1].reserved_root{
                    node.reserved_child=true;
                }
                nodes[depth]=node;depth+=1;
            }
            2=>{
                if depth==0{return Err(Error::Structure);}
                depth-=1;let node=nodes[depth];
                if node.reserved_root&&(node.a!=nodes[0].a||node.s!=nodes[0].s||!node.ranges_empty||node.disabled){
                    return Err(Error::Unsupported);
                }
                if !node.disabled&&(node.memory||node.reserved_child){
                    if node.reserved_child&&!nodes[1].ranges_empty{return Err(Error::Unsupported);}
                    let data=node.reg.ok_or(Error::Unsupported)?;
                    let parent=nodes[depth-1];
                    regs(&mut out,node.reserved_child,data,parent.a,parent.s)?;
                }
            }
            3=>{
                if depth==0{return Err(Error::Structure);}
                let n=be32(st,i)? as usize;let off=be32(st,i+4)? as usize;i+=8;
                let name=cstr(strings,off)?;let data=span(st,i,n)?;
                i=aligned(i.checked_add(n).ok_or(Error::Bounds)?)?;
                let node=&mut nodes[depth-1];
                match name{
                    b"#address-cells" if n==4=>node.a=be32(data,0)?,
                    b"#size-cells" if n==4=>node.s=be32(data,0)?,
                    b"reg"=>node.reg=Some(data),
                    b"device_type" if depth==2&&data==b"memory\0"=>node.memory=true,
                    b"status" if data!=b"okay\0"&&data!=b"ok\0"=>node.disabled=true,
                    b"ranges" if node.reserved_root=>node.ranges_empty=data.is_empty(),
                    _=>{}
                }
            }
            4=>{}
            9=>{if depth!=0||!root_seen{return Err(Error::Structure);}break;}
            _=>return Err(Error::Structure)
        }
    }
    if out.ram_count==0{return Err(Error::MissingMemory);}
    for i in 0..out.ram_count{
        for j in 0..i{if out.ram[i].overlaps(out.ram[j]){return Err(Error::Structure);}}
    }
    Ok(out)
}
#[cfg(test)]
mod tests{
    extern crate std;
    use super::*;
    use std::vec::Vec;
    fn word(v:&mut Vec<u8>,n:u32){v.extend_from_slice(&n.to_be_bytes());}
    fn node(v:&mut Vec<u8>,name:&[u8]){
        word(v,1);v.extend_from_slice(name);v.push(0);while v.len()%4!=0{v.push(0);}
    }
    fn prop(v:&mut Vec<u8>,off:u32,data:&[u8]){
        word(v,3);word(v,data.len() as u32);word(v,off);v.extend_from_slice(data);
        while v.len()%4!=0{v.push(0);}
    }
    fn fixture()->Vec<u8>{
        let strings=b"#address-cells\0#size-cells\0reg\0";
        let mut st=Vec::new();node(&mut st,b"");
        prop(&mut st,0,&2u32.to_be_bytes());prop(&mut st,15,&2u32.to_be_bytes());
        node(&mut st,b"memory@40000000");
        let mut reg=Vec::new();word(&mut reg,0);word(&mut reg,0x40000000);
        word(&mut reg,0);word(&mut reg,0x10000000);prop(&mut st,27,&reg);
        word(&mut st,2);word(&mut st,2);word(&mut st,9);
        let so=72;let to=so+st.len();let total=to+strings.len();
        let mut b=Vec::new();
        for x in [MAGIC,total as u32,so as u32,to as u32,40,17,16,0,strings.len() as u32,st.len() as u32]{word(&mut b,x);}
        b.extend_from_slice(&0x40000000u64.to_be_bytes());b.extend_from_slice(&4096u64.to_be_bytes());
        b.extend_from_slice(&[0;16]);b.extend_from_slice(&st);b.extend_from_slice(strings);b
    }
    #[test] fn memory_and_reserve(){
        let b=fixture();let x=parse(&b).unwrap();
        assert_eq!(x.ram_count,1);assert_eq!(x.ram[0],Range{start:0x40000000,end:0x50000000});
        assert_eq!(x.reserved_count,1);
    }
    #[test] fn malformed(){
        let b=fixture();
        for n in 0..b.len(){assert!(parse(&b[..n]).is_err());}
        let mut bad=b.clone();bad[0]=0;assert!(parse(&bad).is_err());
        let mut bad=b.clone();bad[8..12].copy_from_slice(&u32::MAX.to_be_bytes());assert!(parse(&bad).is_err());
    }
}
