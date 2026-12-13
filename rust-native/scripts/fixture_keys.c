/* Test-only deterministic keyboard events, never shipped as runtime library. */
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
static int frame=-1;
int SDL_PollEvent(void*event){(void)event;frame++;return 0;}
const uint8_t*SDL_GetKeyboardState(int*n){static uint8_t keys[512];memset(keys,0,sizeof keys);if(n)*n=512;const char*mode=getenv("BRICKRUST_FIXTURE_KEYS");if(mode&&strcmp(mode,"attack")==0)keys[27]=1;if(mode&&strcmp(mode,"slot")==0){if(frame==0)keys[81]=1;if(frame==1)keys[40]=1;}if(mode&&strcmp(mode,"heal")==0&&frame==0)keys[47]=1;if(mode&&strcmp(mode,"options")==0){if(frame%2==0&&frame>0&&frame<9)keys[81]=1;if(frame%2==1&&frame<10)keys[40]=1;}if(mode&&strcmp(mode,"tour")==0){if(frame%2==0&&frame<9)keys[81]=1;if(frame==9)keys[40]=1;}if(mode&&strcmp(mode,"tools")==0){if(frame==8||frame==13||frame==15||frame==19||frame==23)keys[81]=1;if(frame==0||frame==2||frame==4||frame==6||frame==9||frame==11||frame==17||frame==21||frame==25)keys[40]=1;}if(mode&&strcmp(mode,"skin")==0){if(frame==0)keys[81]=1;if(frame==1)keys[40]=1;}if(mode&&strcmp(mode,"trade")==0){if(frame==0||frame==2)keys[42]=1;if(frame==1)keys[40]=1;}return keys;}
