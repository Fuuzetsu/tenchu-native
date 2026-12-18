#include "host.h"
#include "audio_api.h"

extern "C" void *memmove(void *, const void *, unsigned);

// The game stores the library objects inline. Keep payloads separate and
// use only the reserved bytes, without changing enclosing class offsets.
namespace {
template<typename T> struct List {
    T *items;
    unsigned size, capacity;
    void push(const T &item) {
        if (size == capacity) {
            capacity = capacity ? capacity * 2 : 4;
            auto *next = (T *)::operator new(capacity * sizeof(T));
            if (size) memcpy(next, items, size * sizeof(T));
            ::operator delete(items);
            items = next;
        }
        items[size++] = item;
    }
    void remove(unsigned index) {
        if (index >= size) fail("Invalid mixer list index", index);
        --size;
        memmove(items + index, items + index + 1, (size - index) * sizeof(T));
    }
    void clear() { ::operator delete(items); *this = {}; }
};

template<class T, class Container>
List<T> &list(const Container *container) {
    static_assert(sizeof(List<T>) <= sizeof(container->storage));
    return *(List<T> *)container->storage;
}

char *&path(const AudioPath &p) { return *(char **)p.storage; }
const char *text(const AudioPath &p) { return path(p) ? path(p) : ""; }
}

AudioPath::AudioPath() : storage{} {}
AudioPath::AudioPath(const char *name) : AudioPath() { *this = name; }
AudioPath::~AudioPath() { delete[] path(*this); }
AudioPath &AudioPath::operator=(const char *src) {
    char *copy = strcpy(new char[strlen(src) + 1], src);
    delete[] path(*this);
    path(*this) = copy;
    return *this;
}
AudioPath &AudioPath::operator=(const AudioPath &other) { return *this = text(other); }
const char *AudioPath::c_str() { return text(*this); }
AudioPath operator+(const AudioPath &prefix, const char *suffix) {
    AudioPath out;
    auto n = strlen(text(prefix));
    auto bytes = new char[n + strlen(suffix) + 1];
    memcpy(bytes, text(prefix), n);
    strcpy(bytes + n, suffix);
    path(out) = bytes;
    return out;
}
AudioPath operator+(const AudioPath &prefix, const AudioPath &suffix) { return prefix + text(suffix); }

TrackIterator::TrackIterator(TrackEntry *entry) : item(entry) {}
TrackEntry &TrackIterator::operator*() const { return *item; }
bool TrackIterator::operator!=(const TrackIterator &r) const { return item != r.item; }
TrackCache::TrackCache() : storage{} {}
TrackCache::~TrackCache() { list<TrackEntry>(this).clear(); }
TrackIterator TrackCache::begin() { return list<TrackEntry>(this).items; }
TrackIterator TrackCache::end() { return begin().item + size(); }
TrackEntry &TrackCache::operator[](unsigned i) { return begin().item[i]; }
unsigned TrackCache::size() const { return list<TrackEntry>(this).size; }
TrackIterator TrackCache::erase(TrackIterator p) {
    list<TrackEntry>(this).remove(p.item - begin().item);
    return p;
}
void TrackCache::push_back(const TrackEntry &e) { list<TrackEntry>(this).push(e); }
TrackIterator findTrack(TrackIterator first, TrackIterator end, const TrackEntry &e) {
    while (first != end && !(*first == e)) ++first.item;
    return first;
}

SampleIterator::SampleIterator(AudioSample **entry) : item(entry) {}
SampleIterator &SampleIterator::operator++() { ++item; return *this; }
AudioSample *&SampleIterator::operator*() const { return *item; }
bool SampleIterator::operator!=(const SampleIterator &r) const { return item != r.item; }
SampleList::SampleList() : storage{} {}
SampleList::~SampleList() { clear(); }
SampleIterator SampleList::begin() { return list<AudioSample *>(this).items; }
SampleIterator SampleList::end() { return begin().item + list<AudioSample *>(this).size; }
AudioSample *&SampleList::operator[](unsigned i) { return begin().item[i]; }
void SampleList::push_back(AudioSample *const &p) { list<AudioSample *>(this).push(p); }
void SampleList::clear() { list<AudioSample *>(this).clear(); }

SampleQueue::SampleQueue() : storage{} {}
SampleQueue::~SampleQueue() { list<unsigned>(this).clear(); }
unsigned SampleQueue::size() const { return list<unsigned>(this).size; }
unsigned &SampleQueue::operator[](unsigned i) { return list<unsigned>(this).items[i]; }
void SampleQueue::pop_front() { list<unsigned>(this).remove(0); }
void SampleQueue::push_back(const unsigned &p) { list<unsigned>(this).push(p); }

FreeSoundSlots::FreeSoundSlots() : storage{} {}
FreeSoundSlots::~FreeSoundSlots() { list<unsigned char>(this).clear(); }
unsigned FreeSoundSlots::size() const { return list<unsigned char>(this).size; }
unsigned char &FreeSoundSlots::front() { return list<unsigned char>(this).items[0]; }
void FreeSoundSlots::pop() { list<unsigned char>(this).remove(0); }
void FreeSoundSlots::push(const unsigned char &slot) { list<unsigned char>(this).push(slot); }

// A deque front erase changes its starting index. AudioMixer::update
// increments the existing iterator after retiring a stream.
namespace {
struct Tracks {
    List<MusicStream *> streams;
    unsigned first;
};
Tracks &tracks(MusicQueue *queue) { return *(Tracks *)queue->storage; }
}
MusicIterator::MusicIterator(void *list, unsigned index) : queue(list), offset(index) {}
MusicIterator &MusicIterator::operator++() { ++offset; return *this; }
bool MusicIterator::operator==(const MusicIterator &r) const { return offset == r.offset && queue == r.queue; }
bool MusicIterator::operator!=(const MusicIterator &r) const { return !(*this == r); }
MusicStream *&MusicIterator::operator*() const {
    auto &q = tracks((MusicQueue *)queue);
    return q.streams.items[offset - q.first];
}
MusicQueue::MusicQueue() : storage{} {}
MusicQueue::~MusicQueue() { tracks(this).streams.clear(); }
MusicIterator MusicQueue::begin() { return {this, tracks(this).first}; }
MusicIterator MusicQueue::end() { return {this, tracks(this).first + tracks(this).streams.size}; }
MusicIterator MusicQueue::erase(MusicIterator p) {
    auto &q = tracks(this);
    unsigned index = p.offset - q.first;
    q.streams.remove(index);
    if (!index) ++q.first;
    return {this, index + q.first};
}
void MusicQueue::push_back(MusicStream *const &p) { tracks(this).streams.push(p); }
MusicIterator findStream(MusicIterator first, MusicIterator last, MusicStream *const &p) {
    while (first != last && *first != p) ++first;
    return first;
}

// A map iterator must survive the removal of its predecessor. Keep the
// original address ordering and stable nodes for the 62 mixer slots.
namespace {
struct Node {
    EffectEntry entry;
    Node *next;
};
struct Effects {
    Node *head;
    unsigned count;
    Node **find(SoundEffect *key) {
        auto link = &head;
        while (*link && (unsigned)(*link)->entry.effect < (unsigned)key) link = &(*link)->next;
        return link;
    }
};
Effects &effects(const EffectMap *map) { return *(Effects *)map->storage; }
}
SoundSlot::SoundSlot(SoundEffect *const &p, const unsigned char &n) : effect(p), slot(n) {}
EffectEntry::EffectEntry(const SoundSlot &s) : effect(s.effect), slot(s.slot) {}
EffectIterator::EffectIterator(EffectEntry *p) : item(p) {}
EffectIterator &EffectIterator::operator++() { item = (EffectEntry *)((Node *)item)->next; return *this; }
bool EffectIterator::operator==(const EffectIterator &r) const { return item == r.item; }
bool EffectIterator::operator!=(const EffectIterator &r) const { return item != r.item; }
EffectEntry *EffectIterator::operator->() const { return item; }
EffectEntry &EffectIterator::operator*() const { return *item; }
EffectMap::EffectMap() : storage{} {}
EffectMap::~EffectMap() { while (size()) erase(begin()); }
unsigned EffectMap::size() const { return effects(this).count; }
EffectIterator EffectMap::begin() { return (EffectEntry *)effects(this).head; }
EffectIterator EffectMap::end() { return nullptr; }
EffectIterator EffectMap::find(SoundEffect *const &key) {
    auto *node = *effects(this).find(key);
    return node && node->entry.effect == key ? &node->entry : nullptr;
}
EffectIterator EffectMap::erase(EffectIterator p) {
    auto link = effects(this).find(p->effect);
    auto node = *link;
    *link = node->next;
    delete node;
    --effects(this).count;
    return (EffectEntry *)*link;
}
InsertResult EffectMap::insert(const EffectEntry &e) {
    auto link = effects(this).find(e.effect);
    if (*link && (*link)->entry.effect == e.effect) return {&(*link)->entry, false};
    *link = new Node{e, *link};
    ++effects(this).count;
    return {&(*link)->entry, true};
}
