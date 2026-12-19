#include "host.h"
#include "file_queue.h"
#include "resource.h"
#include "task.h"

FileQueue fileQueue;
FileQueue::FileQueue() {}
FileQueue::~FileQueue() {}
void FileQueue::init(BlockPool *) { request(HostInitFiles); }
void FileQueue::shutdown() { request(HostShutdownFiles); }

namespace {
struct Transfer {
    unsigned allocate;
    const char *path;
    void **buffer;
    unsigned size;
    unsigned offset;
};

int resource(Transfer transfer, signed char *ready) {
    return request(HostReadResource, (unsigned)&transfer, (unsigned)ready);
}

}
void updateResourceRead(void *task) {
    if (request(HostUpdateFileRead, (unsigned)task)) destroyTask((Task *)task);
}

char mediaRoot[512] = "D:\\Media\\";
void initResourceReads(int, int, int) { request(HostInitResourceReads); }
void pollResourceReads() { request(HostPollResourceReads); }
int readResource(const char *path, void *buffer, int offset, int size, signed char *ready) {
    return resource({0, path, &buffer, (unsigned)size, (unsigned)offset}, ready);
}
int allocateResource(const char *path, void **buffer, int offset, int size, signed char *ready, int) {
    return resource({1, path, buffer, (unsigned)size, (unsigned)offset}, ready);
}
int readResourceFile(const char *path, void *buffer, int size, signed char *ready) {
    return readResource(path, buffer, 0, size, ready);
}

FileReadTask *startFileRead(const char *path, void *buffer, int size, unsigned char *done) {
    unsigned args[] = {(unsigned)path, (unsigned)buffer, (unsigned)size, (unsigned)done};
    return (FileReadTask *)request(HostStartFileRead, (unsigned)args, (unsigned)updateResourceRead);
}

void *allocateFileBuffer(int, unsigned size) {
    void *buffer = nullptr;
    resourcePool.allocate(&buffer, size);
    return buffer;
}
void freeFileBuffer(void *buffer) { resourcePool.release(&buffer); }
