#include "host.h"
#include "movie.h"
#include "game_state.h"
#include "screen.h"
#include "save.h"

int movieFrameIndex, movieFullScreen, movieTarget;
float movieTime;
signed char movieStopRequested;
Texture *movieTextures[2];
MovieRect movieRect;
MovieRect::operator float *() { return &left; }
MovieInfo movieInfo;
const char *storyMovies[6], *mapPreviewMovies[31], *tutorialMovies[3][9];

namespace {
char paths[64][64];

int open(const char *path, unsigned flags) {
    auto result = request(HostMovieOpen, (unsigned)path, flags, gameSave.data.musicVolume, (unsigned)&movieInfo);
    if (result & 2) {
        for (auto &texture : movieTextures) {
            if (CreateTexture(movieInfo.width, movieInfo.height, 1, 0, 0x24, 0, &texture))
                fail("Movie target creation failed");
        }
    }
    if (result & 1) movieStopRequested = 0;
    return result & 1;
}
}

void resetMovie() {
    if (!storyMovies[0]) {
        request(HostMoviePaths, (unsigned)paths);
        int i = 0;
        for (auto &path : storyMovies) path = paths[i++];
        for (auto &path : mapPreviewMovies) path = paths[i++];
        for (auto &category : tutorialMovies)
            for (auto &path : category) path = paths[i++];
    }
    movieTarget = 1;
    movieFrameIndex = -1;
}

void closeMovie() {
    request(HostMovieClose);
    for (int i = 1; i >= 0; --i) {
        if (movieTextures[i]) releaseGraphicsResource(movieTextures[i]);
        movieTextures[i] = nullptr;
    }
    resetMovie();
}

int openMovie(const char *path, int repeat) { return open(path, repeat ? 2 : 0); }
int openStreamedMovie(const char *path) { return open(path, 1); }
void setMovieRate(unsigned rate) { request(HostMovieRate, rate); }

int advanceMovie() {
    unsigned flags = (gameFlags & Timing50Hz ? 1 : 0) | (movieStopRequested ? 2 : 0);
    int display[2];
    unsigned targets[2];
    for (int i = 0; i < 2; ++i)
        targets[i] = movieTextures[i] ? ((unsigned *)movieTextures[i])[1] : 0;
    int playing = request(HostMovieFrame, targets[0], targets[1], flags, (unsigned)display);
    movieFrameIndex = display[0];
    movieTarget = display[1];
    return playing;
}
