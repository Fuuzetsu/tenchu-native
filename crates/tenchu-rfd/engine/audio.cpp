#include "host.h"
#include "audio_api.h"
#include "game_state.h"

extern "C" float exp2f(float);

// The game's 30 Hz mixer and 60 Hz controller share a deterministic
// timeline. Host devices receive the samples after the game has advanced.
AudioService::AudioService(unsigned rate)
    : active(true), quitting(false), thread(nullptr), unknown28(0), frequency(rate) {}
AudioService::~AudioService() = default;
bool AudioService::setPriority(int) { return true; }
static unsigned long long samples;
unsigned sessionMilliseconds() { return samples / 48; }

namespace {
struct Listener {
    ApiVector3 position, front, up;
};
Listener listener;

struct Voice {
    unsigned channels, rate, bits;
    int volume, pitch, left, right;
    ApiVector3 position;
    float minimum, maximum, rolloff;
    unsigned spatial, music;
};

struct Output;
Output *outputs;
struct Output final : SoundStream {
    Voice voice = {};
    Output *next = outputs;
    unsigned references = 1;
    bool paused = false;
    StreamPacket packets[8];
    unsigned head = 0, count = 0;
    unsigned long long cursor = 0;
    void (*callback)(void *, unsigned, unsigned);
    void *context;

    explicit Output(MusicStream *stream) : callback(nullptr), context(nullptr) {
        voice.music = (unsigned)stream;
        outputs = this;
    }
    explicit Output(StreamDescription *d) : callback(d->callback), context(d->context) {
        auto &format = *d->format;
        voice.channels = format.channels;
        voice.rate = format.sampleRate;
        voice.bits = format.bitsPerSample;
        voice.spatial = d->flags & 16;
        outputs = this;
    }
    unsigned retain() override { return ++references; }
    unsigned release() override {
        if (--references) return references;
        auto **link = &outputs;
        while (*link != this) link = &(*link)->next;
        *link = next;
        delete this;
        return 0;
    }
    int getInfo(void *) override { return -1; }
    int getStatus(unsigned *status) override { *status = count ? 0x10000 : 0; return 0; }
    int process(StreamPacket *packet, StreamPacket *) override {
        if (count == 8) fail("RFD audio queue overflow");
        *packet->status = 0x8000000a;
        packets[(head + count++) % 8] = *packet;
        return 0;
    }
    int discontinuity() override { return 0; }

    void finish(unsigned status) {
        auto packet = packets[head];
        head = (head + 1) % 8;
        --count;
        *packet.status = status;
        if (callback) callback(context, packet.context, status);
    }
    void flush() {
        while (count) finish(1);
        cursor = 0;
    }
    void advance(bool audible) {
        if (voice.music) {
            request(HostMusicAdvance, voice.music, audible);
            return;
        }
        if (paused || !count) return;
        unsigned stride = voice.channels * (voice.bits / 8);
        if (!stride || !voice.rate) fail("Invalid PCM packet format");
        unsigned step = unsigned(voice.rate * (voice.pitch ? exp2f(voice.pitch / 4096.0f) : 1.0f));
        if (!step) fail("Invalid audio playback rate");
        unsigned offset = 0;
        while (count && offset < 800) {
            auto &packet = packets[head];
            auto end = (unsigned long long)(packet.size / stride) * 48000;
            if (cursor >= end) {
                cursor -= end;
                finish(0);
                continue;
            }
            unsigned frames = (end - cursor + step - 1) / step;
            if (frames > 800 - offset) frames = 800 - offset;
            if (audible) {
                struct Slice {
                    void *data;
                    unsigned size, cursor, step, offset, frames;
                } slice = {packet.data, packet.size, (unsigned)cursor, step, offset, frames};
                request(HostMix, (unsigned)&voice, (unsigned)&slice, (unsigned)&listener);
            }
            offset += frames;
            cursor += (unsigned long long)frames * step;
            if (cursor >= end) {
                cursor -= end;
                finish(0);
            }
        }
    }
};

bool servicing;
void advanceDevice(bool audible) {
    for (Output *output = outputs; output; output = output->next) output->advance(audible);
    samples += 800;
}
}

// The stream keeps its original packet storage until the remaining audio
// objects leave the shared heap. A reused slot can contain the tail of a song.
MusicStream::MusicStream(AudioMixer *owner) : mixer(owner), decoder(nullptr), output(nullptr), endFlag(false) {}
MusicStream::~MusicStream() {
    request(HostMusicClose, (unsigned)this, (unsigned)packets);
    if (output) output->release();
}
int MusicStream::open(const char *path) {
    int result = request(HostMusicOpen, (unsigned)this, (unsigned)path, (unsigned)packets);
    endFlag = result < 0;
    return result;
}
int MusicStream::update() {
    if (!output) output = new Output(this);
    return request(HostMusicUpdate, (unsigned)this);
}
void MusicStream::release() {
    request(HostMusicRelease, (unsigned)this);
    mixer->retireStream(this);
}
bool MusicStream::canRelease() { return endFlag || request(HostMusicReleasable, (unsigned)this); }
bool MusicStream::finished() { return endFlag; }
bool MusicStream::stopped() { return request(HostMusicStopped, (unsigned)this); }
int MusicStream::play(bool loop) { return request(HostMusicPlay, (unsigned)this, loop); }
int MusicStream::stop() { return request(HostMusicStop, (unsigned)this); }
int MusicStream::pause() { return request(HostMusicPause, (unsigned)this); }
int MusicStream::resume() { return request(HostMusicResume, (unsigned)this); }
int MusicStream::setPitch(int value) { return request(HostMusicPitch, (unsigned)this, value); }
int MusicStream::setMixerLevel(int value) { return request(HostMusicLevel, (unsigned)this, value); }

void mixTick() {
    if (frameTimers[TotalFrames] & 1) {
        servicing = true;
        gameAudio->mixer->service();
        servicing = false;
    }
    advanceDevice(true);
}

extern "C" {
void RtlInitializeCriticalSection(void *) {}
void RtlEnterCriticalSection(void *) {}
void RtlLeaveCriticalSection(void *) {}
unsigned SleepEx(unsigned, int) { return 0; }
int createAudioDevice(void *, void **out, void *) { *out = &listener; return 0; }
unsigned releaseAudioDevice(void *) { return 0; }
void enableSpatialAudio() {}
int setSpatialScale(void *, float, unsigned) { return 0; }
int setDistanceFactor(void *, float, unsigned) { return 0; }
int downloadEffectsImage(const char *, const unsigned *, unsigned, void **out) {
    *out = &listener;
    return 0;
}
int commitAudioChanges(void *) { return 0; }
void serviceAudioDevice() {
    // A synchronous bank close can wait for retiring samples. Drain their
    // device time without running another game tick or blocking the host.
    if (!servicing) advanceDevice(false);
}
int setDevicePosition(void *, float x, float y, float z, unsigned) {
    listener.position = {x,y,z};
    return 0;
}
int setDeviceOrientation(void *, float x, float y, float z, float ux, float uy, float uz, unsigned) {
    listener.front = {x,y,z};
    listener.up = {ux,uy,uz};
    return 0;
}
int setDeviceEnvironment(void *, const AudioEnvironment *, unsigned) { return 0; }
void makePcmFormat(unsigned short channels, unsigned rate, unsigned short bits, SampleFormat *f) {
    unsigned short stride = channels * (bits / 8);
    *f = {1,channels,rate,rate * stride,stride,bits,0,0};
}
int createSoundStream(void *, StreamDescription *desc, SoundStream **out, void *) {
    *out = new Output(desc);
    return 0;
}
int pauseSoundStream(SoundStream *stream, unsigned mode) {
    if (stream) static_cast<Output *>(stream)->paused = mode;
    return 0;
}
int flushSoundStream(SoundStream *stream, long long, unsigned) {
    static_cast<Output *>(stream)->flush();
    return 0;
}
int stopSoundStream(SoundStream *stream, long long, unsigned) {
    return pauseSoundStream(stream, 1);
}
int setStreamPitch(SoundStream *stream, int pitch) { static_cast<Output *>(stream)->voice.pitch = pitch; return 0; }
int setBufferVolume(void *output, int level) { static_cast<Output *>(output)->voice.volume = level; return 0; }
int setBufferPosition(void *output, float x, float y, float z, unsigned) {
    static_cast<Output *>(output)->voice.position = {x,y,z};
    return 0;
}
int setBufferMinDistance(void *output, float v, unsigned) { static_cast<Output *>(output)->voice.minimum = v; return 0; }
int setBufferMaxDistance(void *output, float v, unsigned) { static_cast<Output *>(output)->voice.maximum = v; return 0; }
int setBufferRolloff(void *output, float v, unsigned) { static_cast<Output *>(output)->voice.rolloff = v; return 0; }
int mixBuffer(void *output, MixBins *bins) {
    Voice &v = static_cast<Output *>(output)->voice;
    for (unsigned i = 0; i < bins->count; ++i) {
        auto level = bins->levels[i];
        if (level.channel == 6) v.left = level.volume;
        if (level.channel == 7) v.right = level.volume;
    }
    return 0;
}
int routeBuffer(void *output, MixBins *bins) { return mixBuffer(output, bins); }
}
