/* SPDX-License-Identifier: CC0-1.0 */
#include "gguf.h"
#define MAX_KV 256u
#define MAX_TENSORS 4096u
#define MAX_ARRAY 1048576u
#define MAX_HEADER (64u * 1024u * 1024u)
typedef struct { const uint8_t *p; size_t n, pos; } reader;
typedef struct { size_t start, len; } span;
static int take(reader *r, size_t n, const uint8_t **p) {
    if (n > r->n-r->pos || n > MAX_HEADER-r->pos) return GG_BOUNDS;
    *p=r->p+r->pos; r->pos+=n; return GG_OK;
}
static int number(reader *r, unsigned n, uint64_t *v) {
    const uint8_t *p; int e=take(r,n,&p); if(e)return e;
    *v=0; for(unsigned i=0;i<n;i++) *v|=(uint64_t)p[i]<<(8*i); return GG_OK;
}
static int string(reader *r, span *s) {
    uint64_t n; int e=number(r,8,&n); if(e)return e;
    if(n>SIZE_MAX)return GG_BOUNDS;
    s->start=r->pos;s->len=(size_t)n;const uint8_t *p;return take(r,s->len,&p);
}
static int equal(reader *r, span a, span b) {
    if(a.len!=b.len)return 0;
    for(size_t i=0;i<a.len;i++)if(r->p[a.start+i]!=r->p[b.start+i])return 0;
    return 1;
}
static int alignment_key(reader *r, span a) {
    const char key[]="general.alignment";
    if(a.len!=sizeof(key)-1)return 0;
    for(size_t i=0;i<a.len;i++)if(r->p[a.start+i]!=(uint8_t)key[i])return 0;
    return 1;
}
static int name_ok(reader *r, span s, size_t limit) {
    if(!s.len||s.len>limit)return 0;
    for(size_t i=0;i<s.len;i++) {uint8_t c=r->p[s.start+i];if(c<33||c>126)return 0;}
    return 1;
}
static unsigned width(uint64_t type) {
    switch(type){case 0:case 1:case 7:return 1;case 2:case 3:return 2;
        case 4:case 5:case 6:return 4;case 10:case 11:case 12:return 8;default:return 0;}
}
static int value(reader *r,uint64_t type) {
    unsigned w=width(type);const uint8_t *p;span s;int e;
    if(w){e=take(r,w,&p);if(e)return e;return type==7&&*p>1?GG_FORMAT:GG_OK;}
    if(type==8)return string(r,&s);
    if(type!=9)return GG_UNSUPPORTED;
    uint64_t item,count;
    if((e=number(r,4,&item))||(e=number(r,8,&count)))return e;
    if(count>MAX_ARRAY)return GG_CAPACITY;
    if(item==8){for(uint64_t i=0;i<count;i++)if((e=string(r,&s)))return e;return GG_OK;}
    w=width(item);if(!w)return GG_UNSUPPORTED;
    e=take(r,(size_t)count*w,&p);if(e)return e;
    if(item==7)for(uint64_t i=0;i<count;i++)if(p[i]>1)return GG_FORMAT;
    return GG_OK;
}
static int mul(uint64_t a,uint64_t b,uint64_t *out){if(b&&a>UINT64_MAX/b)return 0;*out=a*b;return 1;}
int phoneai_gguf_index(const uint8_t *file,size_t len,uint64_t budget,gg_tensor *out,size_t cap,gg_index *index){
    if(!file||!index||(!out&&cap))return GG_FORMAT;
    index->count=0;index->data_offset=0;index->payload_bytes=0;
    reader r={file,len,0};uint64_t magic,version,nt,nk,type,align=32;int e;
    if((e=number(&r,4,&magic))||(e=number(&r,4,&version))||(e=number(&r,8,&nt))||(e=number(&r,8,&nk)))return e;
    if(magic!=0x46554747u)return GG_FORMAT;
    if(version!=3)return GG_UNSUPPORTED;
    if(!nt)return GG_FORMAT;
    if(nt>cap||nt>MAX_TENSORS||nk>MAX_KV)return GG_CAPACITY;
    span keys[MAX_KV];
    for(size_t i=0;i<nk;i++){
        span k;if((e=string(&r,&k)))return e;
        if(!name_ok(&r,k,65535))return GG_FORMAT;
        for(size_t j=0;j<i;j++)if(equal(&r,k,keys[j]))return GG_FORMAT;
        keys[i]=k;if((e=number(&r,4,&type)))return e;
        if(alignment_key(&r,k)){
            if(type!=4)return GG_FORMAT;
            if((e=number(&r,4,&align)))return e;
            if(align<8||align>4096||(align&(align-1)))return GG_UNSUPPORTED;
        }else if((e=value(&r,type)))return e;
    }
    for(size_t i=0;i<nt;i++){
        span name;uint64_t rank,offset,block,unit;
        if((e=string(&r,&name)))return e;
        if(!name_ok(&r,name,64))return GG_FORMAT;
        for(size_t j=0;j<i;j++)if(equal(&r,name,(span){(size_t)out[j].name_offset,(size_t)out[j].name_len}))return GG_FORMAT;
        if((e=number(&r,4,&rank)))return e;
        if(!rank||rank>4)return GG_FORMAT;
        gg_tensor *t=&out[i];for(unsigned j=0;j<4;j++)t->dims[j]=1;
        for(unsigned j=0;j<rank;j++) {if((e=number(&r,8,&t->dims[j])))return e;if(!t->dims[j])return GG_FORMAT;}
        if((e=number(&r,4,&type))||(e=number(&r,8,&offset)))return e;
        switch(type){case 0:block=1;unit=4;break;case 1:block=1;unit=2;break;
            case 2:block=32;unit=18;break;case 8:block=32;unit=34;break;default:return GG_UNSUPPORTED;}
        if(t->dims[0]%block||offset%align)return GG_FORMAT;
        uint64_t bytes=t->dims[0]/block;
        if(!mul(bytes,unit,&bytes))return GG_BOUNDS;
        for(unsigned j=1;j<rank;j++)if(!mul(bytes,t->dims[j],&bytes))return GG_BOUNDS;
        t->rank=(uint32_t)rank;t->type=(uint32_t)type;t->offset=offset;t->bytes=bytes;t->name_offset=name.start;t->name_len=name.len;
    }
    uint64_t start=((uint64_t)r.pos+align-1)&~(align-1),end=0;
    if(start>len)return GG_BOUNDS;
    for(size_t i=0;i<nt;i++){
        gg_tensor *t=&out[i];
        if(t->offset>len-start||t->bytes>len-start-t->offset)return GG_BOUNDS;
        uint64_t hi=t->offset+t->bytes;
        if(hi>budget)return GG_BUDGET;
        for(size_t j=0;j<i;j++)if(t->offset<out[j].offset+out[j].bytes&&out[j].offset<hi)return GG_FORMAT;
        if(hi>end)end=hi;
    }
    for(size_t i=0;i<nt;i++)out[i].offset+=start;
    index->count=nt;index->data_offset=start;index->payload_bytes=end;return GG_OK;
}
/* Exact finite binary16 scale times signed integer, expressed as binary32 bits.
 * Integer mantissa product <= 2047*128; resulting nonzero values are normal f32. */
static uint32_t scaled(uint16_t half,int q){
    unsigned exp=(half>>10)&31, mant=half&1023;
    uint32_t sign=((uint32_t)(half>>15)^(q<0))<<31;
    unsigned mag=(exp?1024+mant:mant)*(unsigned)(q<0?-q:q);
    if(!mag)return sign;
    unsigned top=0;for(unsigned x=mag;x>>=1;)top++;
    int power=(exp?(int)exp-25:-24)+(int)top;
    return sign|((uint32_t)(power+127)<<23)|((mag<<(23-top))&0x7fffff);
}
int phoneai_dequant32(uint32_t type,const uint8_t *block,size_t len,uint32_t *out){
    if(!block||!out)return GG_FORMAT;
    size_t need=type==2?18:type==8?34:0;
    if(!need)return GG_UNSUPPORTED;
    if(len!=need)return GG_BOUNDS;
    uint16_t h=(uint16_t)block[0]|((uint16_t)block[1]<<8);
    if(((h>>10)&31)==31)return GG_FORMAT;
    for(unsigned i=0;i<32;i++){
        unsigned v=block[2+(type==2?i%16:i)];
        int q=type==2?(int)(i<16?v&15:v>>4)-8:(v<128?(int)v:(int)v-256);
        out[i]=scaled(h,q);
    }
    return GG_OK;
}
