#include "host.h"
#include "audio_sample.h"
#include "file_queue.h"
#include "media_archive.h"
#include "save_storage.h"

const char *MediaDirectory::path() { return filename; }
TextureIndex::~TextureIndex() {}

void showDiscError(int error) { fail("RFD disc read failed", error); }

namespace {
struct File {
    char path[512];
    unsigned position;
};
File files[64];
unsigned lastError;
const char savePath[] = "U:\\Player&Option\\saved game.dat";

File &handle(int id) {
    if (id <= 0 || id > 64 || !files[id - 1].path[0]) fail("Invalid file handle", id);
    return files[id - 1];
}
}

extern "C" {
int CreateFileA(const char *path, unsigned, unsigned, void *, unsigned disposition, unsigned, int) {
    if (strlen(path) >= sizeof(File::path)) fail("RFD path too long");
    if (request(HostFileSize, (unsigned)path) == ~0u) {
        if (disposition != OpenAlways || !request(HostResize, (unsigned)path, 0)) {
            lastError = 2;
            return InvalidHandle;
        }
    }
    for (int i = 0; i < 64; ++i) {
        if (!files[i].path[0]) {
            strcpy(files[i].path, path);
            files[i].position = 0;
            return i + 1;
        }
    }
    fail("Too many open RFD files");
}

int CloseHandle(int id) {
    if (id >= 1 && id <= 64) handle(id).path[0] = 0;
    return 1;
}

unsigned GetFileSize(int id, unsigned *high) {
    if (high) *high = 0;
    return request(HostFileSize, (unsigned)handle(id).path);
}

unsigned SetFilePointer(int id, int delta, int *high, unsigned origin) {
    if (origin != FromStart || (high && *high) || delta < 0) return ~0u;
    return handle(id).position = delta;
}

int SetEndOfFile(int id) {
    auto &file = handle(id);
    return request(HostResize, (unsigned)file.path, file.position);
}

int ReadFile(int id, void *out, unsigned size, unsigned *count, void *overlapped) {
    auto &file = handle(id);
    auto io = (unsigned *)overlapped;
    unsigned offset = io ? io[2] : file.position;
    unsigned n = request(HostRead, (unsigned)file.path, offset, (unsigned)out, size);
    if (n == ~0u) return 0;
    if (count) *count = n;
    if (io) io[1] = n;
    else file.position += n;
    return 1;
}

int ReadFileEx(int id, void *out, unsigned size, AudioRead *io, AudioReadCallback complete) {
    unsigned n;
    if (!ReadFile(id, out, size, &n, io)) return 0;
    complete(0, n, io);
    return 1;
}

int GetOverlappedResult(int, unsigned *io, unsigned *bytes, int) {
    *bytes = io[1];
    return 1;
}

int WriteFile(int id, const void *src, unsigned size, unsigned *count, void *) {
    auto &file = handle(id);
    if (!request(HostWrite, (unsigned)file.path, file.position, (unsigned)src, size)) return 0;
    *count = size;
    file.position += size;
    return 1;
}

unsigned GetLastError() { return lastError; }
unsigned GetDiskSectorSizeA(const char *) { return 512; }
int CreateDirectoryA(const char *, void *) { return 1; }
int DeleteFileA(const char *path) { return request(HostDelete, (unsigned)path); }

// The only directory search is GameAudio::clearBankDirectory, which
// deletes every matching file in a per-language, instance-local cache.
int FindFirstFileA(const char *pattern, FindData *) {
    request(HostClearCache, (unsigned)pattern);
    return InvalidHandle;
}
int FindNextFileA(int, FindData *) { return 0; }

int CreateEventA(void *, int, int, const char *) { return 65; }
int ResetEvent(int) { return 1; }
unsigned WaitForSingleObject(int, unsigned) { return 0; }
int CreateThread(void *, unsigned, unsigned (*)(void *), void *, unsigned, unsigned *) { return 66; }
void ExitThread(unsigned) { fail("Unexpected worker exit"); }
}

// Drain only the head: enqueue and poll still use the game's FIFO and
// caller-owned completion flags. No worker or racing host memory access.
int openQueuedFile(FileQueue *, FileRequest *, int);
int transferQueuedFile(FileQueue *, FileRequest *, int);
extern "C" int SetEvent(int) {
    auto *job = fileQueue.head;
    if (!fileQueue.stopping && job && job->operation != FileDone) {
        bool writing = job->operation == WriteData;
        bool writable = writing || job->operation == ReadOrCreate || job->operation == AllocateReadOrCreate;
        if (!openQueuedFile(&fileQueue, job, writable) || !transferQueuedFile(&fileQueue, job, writing))
            fail(job->path, job->offset);
        job->operation = FileDone;
    }
    return 1;
}

const char *filePath(int id) { return handle(id).path; }

extern "C" {
unsigned XCreateSaveGame(const char *, const unsigned short *, unsigned mode, unsigned,
                         char *directory, unsigned capacity) {
    if (mode == OpenExisting && request(HostFileSize, (unsigned)savePath) == ~0u) return 2;
    if (capacity < sizeof("U:\\Player&Option")) return 1;
    strcpy(directory, "U:\\Player&Option");
    return 0;
}
unsigned XDeleteSaveGame(const char *, const unsigned short *) {
    return !request(HostDelete, (unsigned)savePath);
}
int GetDiskFreeSpaceExA(const char *, unsigned long long *available,
                        unsigned long long *total, unsigned long long *free) {
    *available = *total = *free = 3 * 16384;
    return 1;
}

// The portable save uses SHA-256 in place of a console-bound signature.
// The original read/write routines digest the complete payload in one call.
static unsigned char digest[32];
unsigned XCalculateSignatureGetSize(unsigned) { return sizeof(digest); }
int XCalculateSignatureBegin(unsigned) { return 1; }
unsigned XCalculateSignatureUpdate(int, const void *data, unsigned size) {
    return request(HostDigest, (unsigned)data, size, (unsigned)digest);
}
unsigned XCalculateSignatureEnd(int, void *out) {
    if (out) memcpy(out, digest, sizeof(digest));
    return 0;
}
}
