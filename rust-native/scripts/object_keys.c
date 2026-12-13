/* Disposable ARM64 fixture input only. Never bundled as runtime library. */
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <dlfcn.h>
static int frame=-1;static void*stick;
static int(*SDL_JoystickAttachVirtual)(int,int,int,int);static void*(*SDL_JoystickOpen)(int);static int(*SDL_JoystickSetVirtualAxis)(void*,int,int16_t);static int(*SDL_JoystickSetVirtualHat)(void*,int,uint8_t);static void(*SDL_JoystickUpdate)(void);
int SDL_Init(uint32_t flags){int(*real)(uint32_t)=dlsym(RTLD_NEXT,"SDL_Init");if(!real)return-1;int rc=real(flags);SDL_JoystickAttachVirtual=dlsym(RTLD_NEXT,"SDL_JoystickAttachVirtual");SDL_JoystickOpen=dlsym(RTLD_NEXT,"SDL_JoystickOpen");SDL_JoystickSetVirtualAxis=dlsym(RTLD_NEXT,"SDL_JoystickSetVirtualAxis");SDL_JoystickSetVirtualHat=dlsym(RTLD_NEXT,"SDL_JoystickSetVirtualHat");SDL_JoystickUpdate=dlsym(RTLD_NEXT,"SDL_JoystickUpdate");const char*m=getenv("BRICK_OBJECT_KEYS");if(rc==0&&SDL_JoystickAttachVirtual&&m&&(!strcmp(m,"hat")||!strcmp(m,"analog"))){int i=SDL_JoystickAttachVirtual(0,6,10,1);if(i>=0){stick=SDL_JoystickOpen(i);for(int a=0;a<6;a++)SDL_JoystickSetVirtualAxis(stick,a,0);SDL_JoystickSetVirtualAxis(stick,2,-32768);SDL_JoystickSetVirtualAxis(stick,5,-32768);SDL_JoystickUpdate();}}return rc;}
int SDL_PollEvent(void*e){(void)e;frame++;const char*m=getenv("BRICK_OBJECT_KEYS");if(stick&&m){SDL_JoystickSetVirtualHat(stick,0,!strcmp(m,"hat")&&frame<3?2:0);SDL_JoystickSetVirtualAxis(stick,0,!strcmp(m,"analog")&&frame<5?20000:0);SDL_JoystickUpdate();}return 0;}
const uint8_t*SDL_GetKeyboardState(int*n){static uint8_t k[512];memset(k,0,sizeof k);if(n)*n=512;const char*m=getenv("BRICK_OBJECT_KEYS");if(!m)return k;
if(!strcmp(m,"hat")&&frame==1)k[40]=1;
if(!strcmp(m,"chest")){if(frame==0)k[42]=1;if(frame==2||frame==4||frame==6)k[79]=1;if(frame==8||frame==12)k[40]=1;if(frame==10)k[27]=1;}
if(!strcmp(m,"furnace")){if(frame==0||frame==2)k[81]=1;if(frame==4)k[40]=1;}
if(!strcmp(m,"use")&&frame==0)k[42]=1;
return k;}
