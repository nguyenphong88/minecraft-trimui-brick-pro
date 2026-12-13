/* Test fixture only. Capture GL4ES's game framebuffer, never ship.
 * This proves rendered content, not physical display presentation. */
#define _GNU_SOURCE
#include <SDL.h>
#include <dlfcn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int movement;
static Uint32 movement_at;
static void key(SDL_Scancode scan, SDL_Keycode code, int pressed) {
    SDL_Event event={0};event.type=pressed?SDL_KEYDOWN:SDL_KEYUP;
    event.key.state=pressed?SDL_PRESSED:SDL_RELEASED;
    event.key.keysym.scancode=scan;event.key.keysym.sym=code;SDL_PushEvent(&event);
}
const Uint8 *SDL_GetKeyboardState(int *count) {
    static const Uint8 *(*original)(int *);
    static Uint8 combined[SDL_NUM_SCANCODES];
    if (!original) original=dlsym(RTLD_NEXT,"SDL_GetKeyboardState");
    int n=0;const Uint8 *actual=original?original(&n):NULL;
    memset(combined,0,sizeof combined);
    if (actual && n>0) memcpy(combined,actual,(size_t)(n<SDL_NUM_SCANCODES?n:SDL_NUM_SCANCODES));
    if (movement) combined[SDL_SCANCODE_SPACE]=1;
    if (movement==1) combined[SDL_SCANCODE_W]=1;
    if (movement==2) combined[SDL_SCANCODE_D]=1;
    if (count) *count=SDL_NUM_SCANCODES;
    return combined;
}

typedef void (*ReadPixels)(int,int,int,int,unsigned int,unsigned int,void*);
void brickPresentSurface(int width, int height) {
    static void (*original)(int,int);
    static Uint32 last;
    static unsigned int captures;
    static int acted;
    int action=0;
    if (acted!='Q') {
        FILE *command=fopen("/tmp/fixture-action","r");
        if (command) {
            action=fgetc(command); fclose(command);
            if (action=='P' || action=='Q' || action=='M') remove("/tmp/fixture-action");
        }
    }
    if (action!='P' && action!='Q' && action!='M') action=0;
    if (!original) original=dlsym(RTLD_NEXT,"brickPresentSurface");
    Uint32 now=SDL_GetTicks();
    const char *duration=getenv("BRICK_FIXTURE_MOVE_MS");
    unsigned long ms=duration?strtoul(duration,NULL,10):4000;
    if (ms<10 || ms>10000) ms=4000;
    if (movement && now-movement_at>=ms) {
        if (movement==1) {
            key(SDL_SCANCODE_W,SDLK_w,0);key(SDL_SCANCODE_D,SDLK_d,1);movement=2;movement_at=now;
        } else {
            key(SDL_SCANCODE_D,SDLK_d,0);key(SDL_SCANCODE_SPACE,SDLK_SPACE,0);movement=0;
            fprintf(stderr,"GAME_FIXTURE_PLAY_INPUT_FINISHED\n");
        }
    }
    if ((!captures || now-last>=60000 || action) && (captures<12 || action)) {
        last=now;
        ReadPixels read_pixels=(ReadPixels)SDL_GL_GetProcAddress("glReadPixels");
        int capture_width=width>512?512:width, capture_height=height>384?384:height;
        if (capture_width>0 && capture_height>0 && read_pixels) {
            unsigned char *pixels=malloc((size_t)capture_width*capture_height*4);
            if (pixels) {
                read_pixels(0,0,capture_width,capture_height,0x1908,0x1401,pixels);
                char path[128];snprintf(path,sizeof path,"/tmp/frame-%02u.ppm",captures++);
                FILE *out=fopen(path,"wb");
                if (out) {
                    fprintf(out,"P6\n%d %d\n255\n",capture_width,capture_height);
                    for (int y=capture_height-1;y>=0;y--) for (int x=0;x<capture_width;x++)
                        fwrite(pixels+((size_t)y*capture_width+x)*4,1,3,out);
                    fclose(out);
                    fprintf(stderr,"GAME_FIXTURE_FRAME=%s ELAPSED_MS=%u\n",path,now);
                }
                free(pixels);
            }
        }
    }
    if (action=='P' || action=='Q' || action=='M') {
        SDL_Event event={0};
        if (action=='P' || action=='M') {
            event.type=SDL_MOUSEMOTION;
            event.motion.x=width/2+(action=='M'?59:0);
            event.motion.y=action=='M'?height/2+56:height/4+58;
            SDL_PushEvent(&event);
            event=(SDL_Event){0};event.type=SDL_MOUSEBUTTONDOWN;
            event.button.button=SDL_BUTTON_LEFT;event.button.state=SDL_PRESSED;
            SDL_PushEvent(&event);
            event.type=SDL_MOUSEBUTTONUP;event.button.state=SDL_RELEASED;
            SDL_PushEvent(&event);
            if (action=='M') {
                movement=1;movement_at=now;
                key(SDL_SCANCODE_W,SDLK_w,1);key(SDL_SCANCODE_SPACE,SDLK_SPACE,1);
                fprintf(stderr,"GAME_FIXTURE_PLAY_INPUT_STARTED\n");
            } else fprintf(stderr,"GAME_FIXTURE_DEMO_CLICK_SENT\n");
        } else {
            event.type=SDL_QUIT;SDL_PushEvent(&event);
            fprintf(stderr,"GAME_FIXTURE_QUIT_SENT after_demo=%d\n",acted=='P');
        }
        acted=action;
    }
    if (original) original(width,height);
}
