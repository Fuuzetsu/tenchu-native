// The remaining tasks use addresses in this buffer. Rust owns all reservations.
#include "host.h"
#include "block_pool.h"

BlockPool resourcePool;
unsigned char resourceMemory[ResourceBytes];

int BlockPool::init(unsigned char *memory, unsigned bytes, unsigned char *, unsigned unit,
                    Allocation *, unsigned slots) {
    external = 1;
    return request(HostInitPool, (unsigned)memory, bytes, unit, slots);
}

void BlockPool::allocate(PoolAddress *handle, unsigned size) {
    request(HostPoolAllocate, (unsigned)handle, size);
}

void BlockPool::release(PoolAddress *handle) {
    request(HostPoolRelease, (unsigned)handle);
}

void BlockPool::resize(PoolAddress *handle, unsigned size) {
    request(HostPoolResize, (unsigned)handle, size);
}
