#include "host.h"

void srand(unsigned seed) { request(HostSeed, seed); }
int rand() { return request(HostRandomInt); }
int randomInt() { return rand(); }
float randomUnit() { return __builtin_bit_cast(float, request(HostRandomUnit)); }
int randomBelow(int limit) { return (int)request(HostRandomBelow, limit); }

unsigned floatBits(float value) { return __builtin_bit_cast(unsigned, value); }
float fabs(float value) { return __builtin_fabsf(value); }
extern "C" float log10f(float);
float log10(float value) { return log10f(value); }

extern "C" {
float sqrtf(float value) { return __builtin_sqrtf(value); }
float fabsf(float value) { return __builtin_fabsf(value); }
float modff(float value, float *integer) {
    *integer = __builtin_truncf(value);
    return __builtin_copysignf(value - *integer, value);
}
int abs(int value) { return value < 0 ? -value : value; }

void *memset(void *dest, int value, unsigned bytes) {
    return __builtin_memset(dest, value, bytes);
}
void *memcpy(void *dest, const void *source, unsigned bytes) {
    return __builtin_memcpy(dest, source, bytes);
}
void *memmove(void *dest, const void *source, unsigned bytes) {
    return __builtin_memmove(dest, source, bytes);
}
int memcmp(const unsigned char *left, const unsigned char *right, unsigned count) {
    for (unsigned i = 0; i < count; ++i)
        if (left[i] != right[i]) return left[i] - right[i];
    return 0;
}
unsigned strlen(const char *text) {
    const char *p = text;
    while (*p) ++p;
    return p - text;
}
char *strcpy(char *dest, const char *src) {
    char *p = dest;
    while ((*p++ = *src++)) {}
    return dest;
}
char *strcat(char *dest, const char *src) {
    strcpy(dest + strlen(dest), src);
    return dest;
}
const char *strchr(const char *text, int ch) {
    do {
        if (*text == ch) return text;
    } while (*text++);
    return nullptr;
}
char *strtok(char *text, const char *sep) {
    static char *next;
    if (text) next = text;
    if (!next) return nullptr;
    while (*next && strchr(sep, *next)) ++next;
    if (!*next) return nullptr;
    char *start = next;
    while (*next && !strchr(sep, *next)) ++next;
    if (*next) *next++ = 0;
    return start;
}
static unsigned lower(unsigned c) { return c >= 'A' && c <= 'Z' ? c + 32 : c; }
static int compare(const char *a, const char *b, unsigned count, bool fold) {
    for (unsigned i = 0; i < count; ++i) {
        unsigned x = (unsigned char)a[i], y = (unsigned char)b[i];
        if (fold) { x = lower(x); y = lower(y); }
        if (x != y || !x) return int(x) - int(y);
    }
    return 0;
}
int strcmp(const char *a, const char *b) { return compare(a, b, ~0u, false); }
int strncmp(const char *a, const char *b, unsigned n) { return compare(a, b, n, false); }
int _stricmp(const char *a, const char *b) { return compare(a, b, ~0u, true); }
int _strnicmp(const char *a, const char *b, unsigned n) { return compare(a, b, n, true); }

// File and HUD format strings used by the recovered code.
int sprintf(char *out, const char *format, ...) {
    __builtin_va_list args;
    __builtin_va_start(args, format);
    char *start = out;
    while (*format) {
        if (*format != '%') {
            *out++ = *format++;
            continue;
        }
        ++format;
        char pad = *format == '0' ? '0' : ' ';
        int width = 0;
        while (*format >= '0' && *format <= '9') width = 10 * width + *format++ - '0';
        const char kind = *format++;
        if (kind == '%') {
            *out++ = '%';
        } else if (kind == 's') {
            auto *s = __builtin_va_arg(args, const char *);
            while (*s) *out++ = *s++;
        } else if (kind == 'd' || kind == 'x' || kind == 'u') {
            int value = __builtin_va_arg(args, int);
            bool negative = kind == 'd' && value < 0;
            unsigned magnitude = negative ? 0u - value : unsigned(value);
            unsigned radix = kind == 'x' ? 16 : 10;
            char digits[12];
            int count = 0;
            do {
                digits[count++] = "0123456789abcdef"[magnitude % radix];
                magnitude /= radix;
            } while (magnitude);
            if (negative && pad == '0') *out++ = '-';
            while (width-- > count + negative) *out++ = pad;
            if (negative && pad == ' ') *out++ = '-';
            while (count) *out++ = digits[--count];
        } else {
            fail("Unknown RFD format specifier", kind);
        }
    }
    *out = 0;
    __builtin_va_end(args);
    return out - start;
}
unsigned wcstombs(char *out, const unsigned short *in, unsigned count) {
    unsigned i = 0;
    for (; i < count && in[i]; ++i) out[i] = (char)in[i];
    if (i < count) out[i] = 0;
    return i;
}
unsigned mbstowcs(unsigned short *out, const char *in, unsigned count) {
    unsigned i = 0;
    for (; i < count && in[i]; ++i) out[i] = (unsigned char)in[i];
    if (i < count) out[i] = 0;
    return i;
}
unsigned short *wcscpy(unsigned short *out, const unsigned short *in) {
    auto *dst = out;
    while ((*dst++ = *in++)) {}
    return out;
}
int swprintf(unsigned short *out, const unsigned short *format, ...) {
    if (format[0] != '%' || format[1] != 'S' || format[2]) fail("Unexpected wide format string");
    __builtin_va_list args;
    __builtin_va_start(args, format);
    auto length = mbstowcs(out, __builtin_va_arg(args, const char *), ~0u);
    __builtin_va_end(args);
    return length;
}

// An instance is discarded as a unit. No process-wide destructor list.
int __cxa_atexit(void (*)(void *), void *, void *) { return 0; }
extern unsigned char __heap_base;
}

// The resource pool handles gameplay allocations. Models, device buffers
// and runtime containers use the remaining linear memory.
namespace {
struct alignas(16) Block {
    unsigned size;
    Block *next;
};
Block *freeList;
unsigned highWater;
}

void *operator new(__SIZE_TYPE__ bytes) {
    if (bytes > 0x7ffffff0) fail("RFD allocation too large", bytes);
    unsigned size = (unsigned(bytes ? bytes : 1) + 15) & ~15u;
    for (auto link = &freeList; *link; link = &(*link)->next) {
        auto block = *link;
        if (block->size < size) continue;
        if (block->size >= size + sizeof(Block) + 16) {
            auto tail = (Block *)((unsigned char *)(block + 1) + size);
            tail->next = block->next;
            tail->size = block->size - size - sizeof(Block);
            block->size = size;
            *link = tail;
        } else {
            *link = block->next;
        }
        return block + 1;
    }
    if (!highWater) highWater = (unsigned)&__heap_base;
    if (size + sizeof(Block) > __builtin_wasm_memory_size(0) * 65536 - highWater)
        fail("RFD device heap exhausted", size);
    auto block = (Block *)highWater;
    highWater += size + sizeof(Block);
    block->size = size;
    return block + 1;
}

void operator delete(void *ptr) noexcept {
    if (!ptr) return;
    auto block = (Block *)ptr - 1;
    auto link = &freeList;
    Block *previous = nullptr;
    while (*link && (unsigned)*link < (unsigned)block) {
        previous = *link;
        link = &previous->next;
    }
    if (*link == block) fail("Duplicate free in RFD device heap", (unsigned)ptr);
    block->next = *link;
    *link = block;
    if ((unsigned)ptr + block->size == (unsigned)block->next) {
        block->size += sizeof(Block) + block->next->size;
        block->next = block->next->next;
    }
    if (previous && (unsigned)(previous + 1) + previous->size == (unsigned)block) {
        previous->size += sizeof(Block) + block->size;
        previous->next = block->next;
    }
}

void *operator new[](__SIZE_TYPE__ n) { return ::operator new(n); }
void operator delete[](void *ptr) noexcept { ::operator delete(ptr); }
void operator delete(void *ptr, __SIZE_TYPE__) noexcept { ::operator delete(ptr); }
void operator delete[](void *ptr, __SIZE_TYPE__) noexcept { ::operator delete(ptr); }
