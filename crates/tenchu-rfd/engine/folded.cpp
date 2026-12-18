// The Xbox linker folded these hooks into three functions. Keep each
// signature for typed indirect calls (see config/symbols.txt in the source).
// 0x13c50
void beginContactPass() {}
void beginFrameEffects() {}
void beginInputFrame() {}
void beginResultTextures() {}
void buildSkyAlternative() {}
void closeBackgroundEntry(void *) {}
void drawDebugBounds(const struct Vec4 *, const Vec4 *, unsigned, int) {}
void drawThunderBackdrop(struct Thunder *) {}
void finishPackets(struct PacketCursor *) {}
void flushModelPass() {}
void idleActor(struct Actor *) {}
void ignoreWindRegion(struct SmokeWind *) {}
void initBackgroundEntry(void *, void *) {}
void prepareHandTrap() {}
void prepareMissionMenu() {}
void prepareResource(int) {}
void prepareResultQuad(struct TexturedPacket *, int) {}
void prepareSolid(struct SolidPacket *, int) {}
void prepareSprite(struct SpritePacket *, int) {}
void refreshActorModel(struct ModelLighting *) {}
void resetProcessEffects() {}
void setLocalPlayers(int) {}
void startStage30Effects() {}
void submitBackgroundEntry(void *, int) {}
void syncCollisionWork() {}

// 0x22f120
int loadResultTexture(unsigned char *, struct ArchiveEntry *, int) { return 0; }
int padRequestState(unsigned, int) { return 0; }
int prepareBackgroundBlock(void *) { return 0; }
void selectPacketLayer(int, int) {}
void selectResultTexture(int, int) {}
int setMotorMap(unsigned, int, const unsigned char *) { return 0; }
int showAllSmoke(struct SmokeParticle *) { return 0; }
int tryPauseEffect(int, unsigned short, unsigned short) { return 0; }
void uploadResultPage(void *, int) {}

// 0x22eb40
int checkModelResource(void *) { return 1; }
int checkModelResource(void *, int) { return 1; }
int resetAmbientChannel(unsigned short) { return 1; }
int setAmbientLevels(unsigned short, unsigned short, unsigned short) { return 1; }
