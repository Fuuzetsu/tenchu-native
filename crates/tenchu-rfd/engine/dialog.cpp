#include "host.h"
#include "application.h"
#include "dialog.h"
#include "draw_queue.h"
#include "message_window.h"
#include "stage.h"

extern const unsigned char warningDDS[0x20080];
extern void *graphicsDevice;

DialogBox warningBox;
SpriteLayout warningLayouts[10];

void initWarningTexture() {
    Texture *texture;
    D3DXCreateTextureFromFileInMemoryEx(graphicsDevice, warningDDS, sizeof(warningDDS),
                                       -1, -1, 1, 0, -1, 1, -1, -1, 0, 0, 0, &texture);
    drawQueue.setTexture(ErrorTexture, texture, 512, 256);
    request(HostWarningLayouts, (unsigned)warningLayouts);
}

void openDialog(DialogBox *dialog, const SpriteLayout *art, unsigned depth, int frames) {
    request(HostOpenDialog, (unsigned)dialog, (unsigned)art, depth, frames);
}

int drawDialog(DialogBox *dialog) {
    return request(HostDrawDialog, (unsigned)dialog);
}

static void tickPrompt(void *task) {
    request(HostTickPrompt, (unsigned)task, gameMode, currentStage, pauseSelection);
}

static_assert(sizeof(MessageWindow) == 368 && sizeof(WindowLayout) == 16);

template <MessageKind Kind>
MessageWindow *openMessageWindow(const WindowLayout *layout, int *ready) {
    return (MessageWindow *)request(HostOpenPrompt, (unsigned)layout, (unsigned)ready,
                                     (unsigned)tickPrompt, Kind == ExitPrompt);
}
template MessageWindow *openMessageWindow<PausePrompt>(const WindowLayout *, int *);
template MessageWindow *openMessageWindow<ExitPrompt>(const WindowLayout *, int *);

void closeMessageWindow(MessageWindow *window) {
    request(HostClosePrompt, (unsigned)window);
}
