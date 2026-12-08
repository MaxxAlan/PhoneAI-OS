/* SPDX-License-Identifier: CC0-1.0 */
#ifndef PHONEAI_GGUF_H
#define PHONEAI_GGUF_H
#include <stdint.h>
#include <stddef.h>
/* Restricted little-endian GGUF v3 reader. All offsets are file-relative.
 * Output is invalid on error. Input and output storage must not overlap. */
enum { GG_OK, GG_FORMAT, GG_BOUNDS, GG_UNSUPPORTED, GG_CAPACITY, GG_BUDGET };
typedef struct { uint64_t offset, bytes, dims[4], name_offset, name_len; uint32_t rank, type; } gg_tensor;
typedef struct { uint64_t count, data_offset, payload_bytes; } gg_index;
int phoneai_gguf_index(const uint8_t *file, size_t len, uint64_t budget, gg_tensor *out, size_t cap, gg_index *index);
/* Output contains IEEE binary32 bit patterns, not C floating point. */
int phoneai_dequant32(uint32_t type, const uint8_t *block, size_t len, uint32_t *out);
#endif
