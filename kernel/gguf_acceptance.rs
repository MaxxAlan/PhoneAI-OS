// SPDX-License-Identifier: CC0-1.0
use phoneai_kernel::gguf::{inspect,dequant32,Tensor};
pub fn run() {
    // Synthetic GGUF v3 containing one Q4_0 tensor of 32 elements, scale 1.
    let file: [u8; 82] = [71,71,85,70,3,0,0,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,120,1,0,0,0,32,0,0,0,0,0,0,0,2,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,60,240,240,240,240,240,240,240,240,240,240,240,240,240,240,240,240];
    let mut out = [Tensor::default();1];
    let idx = inspect(&file,18,&mut out).unwrap_or_else(|_|crate::fail("GGUF fixture"));
    if idx.count!=1 || idx.data_offset!=64 || out[0].bytes!=18 || out[0].offset!=64 || out[0].kind!=2 {
        crate::fail("GGUF index");
    }
    if inspect(&file,17,&mut out).is_ok() || inspect(&file[..file.len()-1],18,&mut out).is_ok() {
        crate::fail("GGUF negative");
    }
    let values=dequant32(2,&file[64..]).unwrap_or_else(|_|crate::fail("GGUF dequant"));
    if values[..16].iter().any(|&x|x!=0xc1000000) || values[16..].iter().any(|&x|x!=0x40e00000) {
        crate::fail("GGUF scale");
    }
    crate::print("GGUF_INDEX_OK\nGGUF_DEQUANT_OK\n");
}
