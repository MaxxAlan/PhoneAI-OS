// SPDX-License-Identifier: CC0-1.0
//! Bounded zero-copy GGUF indexing and exact FP16-scale integer dequantization.
#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct Tensor {
    pub offset: u64,
    pub bytes: u64,
    pub dims: [u64; 4],
    pub name_offset: u64,
    pub name_len: u64,
    pub rank: u32,
    pub kind: u32,
}
#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct Index { pub count: u64, pub data_offset: u64, pub payload_bytes: u64 }
const _: () = {
    assert!(core::mem::size_of::<Tensor>() == 72);
    assert!(core::mem::size_of::<Index>() == 24);
    assert!(core::mem::offset_of!(Tensor, kind) == 68);
};
extern "C" {
    fn phoneai_gguf_index(file: *const u8, len: usize, budget: u64, out: *mut Tensor, cap: usize, index: *mut Index) -> i32;
    fn phoneai_dequant32(kind: u32, block: *const u8, len: usize, out: *mut u32) -> i32;
}
/// Budget bounds the payload extent, not the input mapping or index storage.
/// Descriptors must be discarded if this returns Err.
pub fn inspect(file: &[u8], budget: u64, out: &mut [Tensor]) -> Result<Index, i32> {
    let mut index = Index::default();
    let rc = unsafe { phoneai_gguf_index(file.as_ptr(), file.len(), budget, out.as_mut_ptr(), out.len(), &mut index) };
    if rc == 0 { Ok(index) } else { Err(rc) }
}
pub fn dequant32(kind: u32, block: &[u8]) -> Result<[u32; 32], i32> {
    let mut out = [0; 32];
    let rc = unsafe { phoneai_dequant32(kind, block.as_ptr(), block.len(), out.as_mut_ptr()) };
    if rc == 0 { Ok(out) } else { Err(rc) }
}
