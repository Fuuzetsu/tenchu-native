#include "host.h"
#include "file_api.h"
#include "file_queue.h"
#include "media_archive.h"
#include "resource.h"
#include "task.h"

const char *MediaDirectory::path() { return filename; }
TextureIndex::~TextureIndex() {}

FileQueue fileQueue;
FileQueue::FileQueue() {}
FileQueue::~FileQueue() {}
void FileQueue::init(BlockPool *) { request(HostInitFiles); }
void FileQueue::shutdown() { request(HostShutdownFiles); }
unsigned FileQueue::poll(int index) { return request(HostPollFile, index); }
unsigned FileQueue::fileSize(const char *path) { return request(HostFileSize, (unsigned)path); }

namespace {
struct Transfer {
    FileOperation operation;
    const char *path;
    void **buffer;
    unsigned size;
    unsigned offset;
};

int resource(Transfer transfer, signed char *ready) {
    return request(HostReadResource, (unsigned)&transfer, (unsigned)ready);
}

void update(void *task) {
    if (request(HostUpdateFileRead, (unsigned)task)) destroyTask((Task *)task);
}
}

int FileQueue::enqueue(FileOperation op, const char *path, void **buffer, unsigned size, unsigned offset) {
    Transfer transfer = {op, path, buffer, size, offset};
    return request(HostEnqueueFile, (unsigned)&transfer);
}

unsigned FileQueue::transfer(FileOperation op, const char *path, void **buffer, unsigned size, unsigned offset) {
    Transfer transfer = {op, path, buffer, size, offset};
    return request(HostTransferFile, (unsigned)&transfer);
}

char mediaRoot[512] = "D:\\Media\\";
void initResourceReads(int, int, int) { request(HostInitResourceReads); }
void pollResourceReads() { request(HostPollResourceReads); }
int readResource(const char *path, void *buffer, int offset, int size, signed char *ready) {
    return resource({ReadExisting, path, &buffer, (unsigned)size, (unsigned)offset}, ready);
}
int allocateResource(const char *path, void **buffer, int offset, int size, signed char *ready, int) {
    return resource({AllocateReadExisting, path, buffer, (unsigned)size, (unsigned)offset}, ready);
}
int readResourceFile(const char *path, void *buffer, int size, signed char *ready) {
    return readResource(path, buffer, 0, size, ready);
}

FileReadTask *startFileRead(const char *path, void *buffer, int size, unsigned char *done) {
    unsigned args[] = {(unsigned)path, (unsigned)buffer, (unsigned)size, (unsigned)done};
    return (FileReadTask *)request(HostStartFileRead, (unsigned)args, (unsigned)update);
}

void *allocateFileBuffer(int, unsigned size) {
    void *buffer = nullptr;
    resourcePool.allocate(&buffer, size);
    return buffer;
}
void freeFileBuffer(void *buffer) { resourcePool.release(&buffer); }

// Only the movie packet reader still uses a file handle.
static char moviePath[512];
const char *filePath(int) { return moviePath; }
extern "C" {
int CreateFileA(const char *path, unsigned, unsigned, void *, unsigned, unsigned, int) {
    if (strlen(path) >= sizeof(moviePath)) fail("RFD movie path too long");
    if (request(HostFileSize, (unsigned)path) == ~0u) return InvalidHandle;
    strcpy(moviePath, path);
    return 1;
}
int CloseHandle(int) { moviePath[0] = 0; return 1; }
int ReadFile(int, void *out, unsigned size, unsigned *count, void *overlapped) {
    auto io = (unsigned *)overlapped;
    unsigned n = request(HostRead, (unsigned)moviePath, io[2], (unsigned)out, size);
    if (count) *count = n;
    io[1] = n;
    return 1;
}
int GetOverlappedResult(int, unsigned *io, unsigned *bytes, int) {
    *bytes = io[1];
    return 1;
}
unsigned GetLastError() { return 2; }
}
