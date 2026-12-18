#include "host.h"
#include "movie.h"
#include "audio_api.h"

const char *filePath(int id);
namespace {
MovieInfo details;
MovieDecoder decoder;
bool stopped;
int open(const char *name, unsigned flags, MovieDecoder **out) {
    stopped = false;
    *out = &decoder;
    return request(HostMovieOpen, (unsigned)name, flags, (unsigned)&details);
}
}
extern "C" {
int createFileMovie(unsigned flags, const char *path, MovieDecoder **out) {
    return open(path, flags, out);
}
int createPacketMovie(unsigned flags, void *, void *ctx, void *, void *, MovieDecoder **out) {
    return open(filePath(((MovieRead *)ctx)->file), flags, out);
}
unsigned char *XPhysicalAlloc(unsigned bytes, unsigned, unsigned, unsigned) {
    return new unsigned char[bytes];
}
void XPhysicalFree(void *data) { delete[] (unsigned char *)data; }
}
MovieRect::operator float *() { return &left; }
void MovieDecoder::describe(MovieInfo *info) { *info = details; }
int MovieDecoder::enableAudio(unsigned, unsigned, MixBins *mix, void *) {
    if (mix && mix->count == 2) return request(HostMovieLevels, mix->levels[0].volume, mix->levels[1].volume);
    return -1;
}
void MovieDecoder::stop() { stopped = true; }
void MovieDecoder::close() { request(HostMovieClose); }
int MovieDecoder::nextFrame(Surface *surface, unsigned *result, unsigned *) {
    *result = stopped ? 2 : request(HostMovieFrame, ((unsigned *)surface)[1]);
    return 0;
}
