/* Fixture only: verify repeated Play clicks and one-shot Quit are delivered. */
#include <SDL.h>
#include <dlfcn.h>
#include <stdio.h>
#include <unistd.h>
#include <stdlib.h>

static int send_action(void (*present)(int,int), int action, int *down, int *up, int *quit) {
    FILE *file=fopen("/tmp/fixture-action","w");
    if (!file) return 1;
    fputc(action,file);fclose(file);
    present(320,240);
    if (!access("/tmp/fixture-action",F_OK)) return 2;
    SDL_Event event;
    while (SDL_PollEvent(&event)) {
        if (event.type==SDL_MOUSEBUTTONDOWN) (*down)++;
        if (event.type==SDL_MOUSEBUTTONUP) (*up)++;
        if (event.type==SDL_QUIT) (*quit)++;
    }
    return 0;
}
int main(void) {
    if (SDL_Init(SDL_INIT_VIDEO)) return 10;
    SDL_Window *window=SDL_CreateWindow("fixture",0,0,320,240,SDL_WINDOW_HIDDEN);
    if (!window) return 11;
    void *library=dlopen("/capture-fixture.so",RTLD_NOW|RTLD_GLOBAL);
    if (!library) { fprintf(stderr,"%s\n",dlerror());return 12; }
    void (*present)(int,int)=dlsym(library,"brickPresentSurface");
    if (!present) return 13;
    int down=0,up=0,quit=0;
    if (send_action(present,'P',&down,&up,&quit) || down!=1 || up!=1 || quit) return 14;
    if (send_action(present,'P',&down,&up,&quit) || down!=2 || up!=2 || quit) return 15;
    setenv("BRICK_FIXTURE_MOVE_MS","50",1);
    if (send_action(present,'M',&down,&up,&quit) || down!=3 || up!=3 || quit) return 18;
    const Uint8 *(*keys)(int *)=dlsym(library,"SDL_GetKeyboardState");
    if (!keys || !keys(NULL)[SDL_SCANCODE_W] || !keys(NULL)[SDL_SCANCODE_SPACE]) return 19;
    SDL_Delay(75);present(320,240);
    if (keys(NULL)[SDL_SCANCODE_W] || !keys(NULL)[SDL_SCANCODE_D]) return 20;
    SDL_Delay(75);present(320,240);
    if (keys(NULL)[SDL_SCANCODE_W] || keys(NULL)[SDL_SCANCODE_D] || keys(NULL)[SDL_SCANCODE_SPACE]) return 21;
    puts("FIXTURE_WORLD_MOVEMENT_PRESS_RELEASE_STATES_PASS");
    if (send_action(present,'Q',&down,&up,&quit) || down!=3 || up!=3 || quit!=1) return 16;
    present(320,240);
    SDL_Event event;while (SDL_PollEvent(&event)) if (event.type==SDL_QUIT) return 17;
    SDL_DestroyWindow(window);SDL_Quit();
    puts("FIXTURE_REPEATED_PLAY_AND_ONESHOT_QUIT_PASS");
    return 0;
}
