#!/usr/bin/env python3
# SPDX-License-Identifier: CC0-1.0
"""Native host execution of the same freestanding C parser and decoder."""
import ctypes as C
import random
import struct
import sys

U8, U32, U64 = C.c_uint8, C.c_uint32, C.c_uint64
class Tensor(C.Structure):
    _fields_ = [('offset', U64), ('bytes', U64), ('dims', U64*4), ('name_offset', U64), ('name_len', U64), ('rank', U32), ('type', U32)]
class Index(C.Structure):
    _fields_ = [('count', U64), ('data_offset', U64), ('payload_bytes', U64)]
assert C.sizeof(Tensor) == 72 and C.sizeof(Index) == 24
lib = C.CDLL(sys.argv[1])
lib.phoneai_gguf_index.argtypes = [C.POINTER(U8), C.c_size_t, U64, C.POINTER(Tensor), C.c_size_t, C.POINTER(Index)]
lib.phoneai_gguf_index.restype = C.c_int
lib.phoneai_dequant32.argtypes = [U32, C.POINTER(U8), C.c_size_t, C.POINTER(U32)]
lib.phoneai_dequant32.restype = C.c_int

def pack(fmt, *v): return struct.pack('<'+fmt, *v)
def string(s): return pack('Q',len(s))+s

def model(tensors, kv=(), align=32, payload=256):
    b = b'GGUF'+pack('IQQ',3,len(tensors),len(kv))
    for key, typ, val in kv: b += string(key)+pack('I',typ)+val
    for name,dims,typ,off in tensors:
        b += string(name)+pack('I',len(dims))+pack('Q'*len(dims),*dims)+pack('IQ',typ,off)
    b += bytes((-len(b))%align)
    return b + bytes(payload)

def inspect(b, budget=256, cap=8):
    arr=(U8*len(b)).from_buffer_copy(b); out=(Tensor*max(cap,1))(); idx=Index()
    rc=lib.phoneai_gguf_index(arr,len(b),budget,out,cap,C.byref(idx))
    return rc, idx, out

def decode(typ, b):
    arr=(U8*len(b)).from_buffer_copy(b); out=(U32*32)()
    return lib.phoneai_dequant32(typ,arr,len(b),out),list(out)

def main():
    kv=[(b'general.alignment',4,pack('I',32)),(b'tokenizer.ggml.tokens',9,pack('IQ',8,2)+string(b'a')+string('你好'.encode())),(b'flags',9,pack('IQ',7,2)+b'\0\1')]
    ts=[(b'a',(32,2),2,0),(b'b',(32,),8,64),(b'c',(4,),0,128),(b'd',(4,),1,160)]
    b=model(ts,kv)
    rc,i,t=inspect(b); assert rc==0 and i.count==4 and i.payload_bytes==168
    assert [x.bytes for x in t[:4]]==[36,34,16,8]
    assert [x.offset-i.data_offset for x in t[:4]]==[0,64,128,160]
    assert [b[x.name_offset:x.name_offset+x.name_len] for x in t[:4]]==[b'a',b'b',b'c',b'd']
    assert inspect(model([(b'x',(32,),2,0)],[(b'general.alignment',4,pack('I',64))],64))[0]==0
    invalid=[(model([(b'a',(31,),2,0)]),1),(model([(b'a',(32,),2,1)]),1),
             (model([(b'a',(32,),2,0),(b'b',(32,),8,0)]),1),
             (model([(b'a',(32,),2,0),(b'a',(32,),8,64)]),1),
             (model([(b'a',(0,),0,0)]),1),(model([(b'a',(32,),12,0)]),3),
             (model([(b'a',((1<<64)-1,2),0,0)]),2),
             (model(ts,[(b'flags',7,b'\x02')]),1),
             (model(ts,[(b'general.alignment',4,pack('I',24))]),3),
             (model(ts,[kv[0],kv[0]]),1),
             (model(ts,[(b'array',9,pack('IQ',8,1048577))]),4),
             (model(ts,[(b'array',9,pack('IQ',9,1))]),3),
             (b'BAD!'+b[4:],1),(b[:4]+pack('I',2)+b[8:],3)]
    for data,expected in invalid: assert inspect(data)[0]==expected,expected
    assert inspect(b,budget=167)[0]==5 and inspect(b,cap=3)[0]==4
    trunc=0
    for n in range(i.data_offset+i.payload_bytes):
        assert inspect(b[:n])[0]!=0,n; trunc+=1
    rng=random.Random(20261208)
    for _ in range(10000):
        data=bytearray(b)
        for _ in range(rng.randrange(1,5)): data[rng.randrange(len(data))]=rng.randrange(256)
        rc,idx,items=inspect(data)
        if rc==0:
            assert 0<idx.count<=8 and idx.payload_bytes<=256 and idx.data_offset+idx.payload_bytes<=len(data)
            ranges=sorted((x.offset,x.offset+x.bytes) for x in items[:idx.count])
            assert all(idx.data_offset<=lo<hi<=len(data) for lo,hi in ranges)
            assert all(ranges[j-1][1]<=ranges[j][0] for j in range(1,len(ranges)))
        else: assert idx.count==0
    count=0
    # Exhaustively cover every finite binary16 scale with both quant layouts.
    for h in range(65536):
        if (h>>10)&31==31: continue
        d=struct.unpack('<e',pack('H',h))[0]
        for typ,qbytes in [(2,bytes((j*17+7)&255 for j in range(16))),(8,bytes((j*19+128)&255 for j in range(32)))]:
            q=[(x&15)-8 for x in qbytes]+[(x>>4)-8 for x in qbytes] if typ==2 else list(struct.unpack('32b',qbytes))
            rc,values=decode(typ,pack('H',h)+qbytes)
            expected=[struct.unpack('<I',pack('f',d*x))[0] for x in q]
            assert rc==0 and values==expected,(h,typ)
            count+=32
    assert decode(2,pack('H',0x7c00)+bytes(16))[0]==1
    assert decode(8,bytes(33))[0]==2 and decode(12,bytes(34))[0]==3
    print(f'GGUF_NATIVE_OK valid=2 negative={len(invalid)+2} truncations={trunc} mutations=10000')
    print(f'DEQUANT_NATIVE_OK float32_bit_comparisons={count} negative=3')
if __name__=='__main__':
    if not __debug__: raise SystemExit('assertions required')
    main()
