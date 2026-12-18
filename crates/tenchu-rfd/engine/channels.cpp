#include "host.h"
#include "model.h"
#include "model_channel.h"
#include "screen.h"

void Model::setMaterialOption(const char *name, unsigned char value) {
    request(HostMaterialOption, (unsigned)this, (unsigned)name, value);
}

int blendModelChannel(ModelLighting *model, int channel, int key, float duration) {
    return request(HostBlendChannel, (unsigned)model, channel, key, __builtin_bit_cast(unsigned, duration));
}
void playModelChannel(ModelLighting *model, int channel, int index, int option) {
    request(HostPlayChannel, (unsigned)model, channel, index, option);
}
int updateModelChannel(ModelChannel *channel) {
    return request(HostUpdateChannel, (unsigned)channel);
}
int applyModelChannel(ModelChannel *channel, ModelLighting *model) {
    return request(HostApplyChannel, (unsigned)channel, (unsigned)model, modelView, displayFlags);
}

static_assert(sizeof(ModelMaterial) == 76 && sizeof(ModelGroup) == 2792);
static_assert(__builtin_offsetof(ModelGroup, materials) == 512);
static_assert(__builtin_offsetof(Model, groupCount) == 0x67);
static_assert(__builtin_offsetof(Model, blends) == 0x110);
static_assert(__builtin_offsetof(ModelLighting, channels) == 176);
static_assert(__builtin_offsetof(ModelLighting, viewDetail) == 380);
static_assert(sizeof(ModelChannel) == 48);
