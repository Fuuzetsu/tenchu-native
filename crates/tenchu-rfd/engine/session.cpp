#include "host.h"
#include "game_state.h"
#include "session_transport.h"

unsigned char storageDeviceType, microphoneType, headphoneType;
void *defaultVoiceMode, *secondaryVoiceMode, *idleVoiceMode;

SessionTimer::SessionTimer() : secondsPerTick(1.0f / 60), start(0), accumulated(0), running(0) {}
int SessionTimer::isRunning() { return running; }
float SessionTimer::seconds() {
    return (accumulated + (running ? frameTimers[TotalFrames] - start : 0)) * secondsPerTick;
}
void SessionTimer::stop() {
    if (running) accumulated += frameTimers[TotalFrames] - start;
    running = 0;
}
void SessionTimer::reset() {
    start = frameTimers[TotalFrames];
    accumulated = 0;
}
void SessionTimer::restart() {
    reset();
    running = 1;
}

SessionSocket::SessionSocket(int socket) : handle(socket) {}
SessionSocket::~SessionSocket() { close(); }
void SessionSocket::close() { handle = -1; }
int SessionSocket::valid() { return handle != -1; }
int SessionSocket::get() { return handle; }
SessionAddress::SessionAddress(const SessionEndpoint &source) : SessionEndpoint(source) {}
SessionAddress::SessionAddress(unsigned short family, unsigned short port)
    : SessionEndpoint{family, __builtin_bswap16(port), 0, {}} {}
SessionAddress::SessionAddress(const unsigned &ip, unsigned short port)
    : SessionEndpoint{2, __builtin_bswap16(port), ip, {}} {}
SessionAddress *SessionAddress::get() { return this; }
SessionIP SessionAddress::ip() { return {address}; }

unsigned readLinkFlags() { return 0; }

extern "C" {
int XOnlineStartup(void *) { return 0; }
int XOnlineCleanup() { return 0; }
int XOnlineFriendsGetAcceptedGameInvite(void *) { return -1; }
}

// No console account or link. Keep local two-player sessions independent.
int SessionSocket::open(int) { return -1; }
int SessionSocket::bind(SessionAddress *) { return -1; }
int SessionSocket::connect(SessionEndpoint *) { return -1; }
int SessionSocket::listen(int) { return -1; }
void SessionSocket::select(int *read, int *write, int *error) {
    if (read) *read = 0;
    if (write) *write = 0;
    if (error) *error = 1;
}
int SessionSocket::control(unsigned, unsigned *) { return -1; }
int SessionSocket::option(int, int, const void *, int) { return -1; }
void SessionSocket::setNonblocking(int) {}
int SessionSocket::read(void *, int) { return -1; }
int SessionSocket::write(const void *, int) { return -1; }
int SessionSocket::accept(SessionEndpoint *) { return -1; }
int SessionSocket::readFrom(void *, int, SessionEndpoint *) { return -1; }
int SessionSocket::writeTo(const void *, int, SessionEndpoint *) { return -1; }
void pollControllerPorts(struct ControllerPort *) {}

extern "C" {
int XGetDeviceEnumerationStatus() { return 0; }
unsigned XGetDevices(void *) { return 0; }
int XGetDeviceChanges(void *, unsigned *added, unsigned *removed) {
    *added = *removed = 0;
    return 0;
}
int XOnlineGetUsers(void *, int *count) { *count = 0; return 0; }
int XOnlineGetLogonUsers() { return 0; }
int XOnlineNotificationIsPending(unsigned, int) { return 0; }
int XOnlineFriendsGetLatest(unsigned, int, void *) { return 0; }
int XNetStartup(void *) { return -1; }
int XNetCleanup() { return 0; }
int WSAStartup(unsigned short, SocketStartupData *) { return -1; }
int WSACleanup() { return 0; }
int WSAGetLastError() { return 10050; }
int recv(int, char *, int, int) { return -1; }
int send(int, const char *, int, int) { return -1; }
int closesocket(int) { return 0; }
unsigned short htons(unsigned short port) { return __builtin_bswap16(port); }
int QueryPerformanceCounter(long long *counter) { *counter = frameTimers[TotalFrames]; return 1; }
void GetLocalTime(void *) { fail("RFD online calendar unavailable"); }
void __cxa_pure_virtual() { fail("Invalid virtual call in RFD"); }
}
