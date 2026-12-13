#define _GNU_SOURCE
#include <stdio.h>
#include <stdlib.h>
#include <sys/resource.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

int main(int argc, char **argv) {
    if (argc < 2) return 64;
    struct timespec start,end;
    clock_gettime(CLOCK_MONOTONIC,&start);
    pid_t child=fork();
    if(child<0)return 71;
    if(!child){execv(argv[1],argv+1);_exit(126);}
    int status=0;struct rusage usage={0};
    if(wait4(child,&status,0,&usage)!=child)return 74;
    clock_gettime(CLOCK_MONOTONIC,&end);
    int code=WIFEXITED(status)?WEXITSTATUS(status):128+WTERMSIG(status);
    long long elapsed=(end.tv_sec-start.tv_sec)*1000LL+(end.tv_nsec-start.tv_nsec)/1000000;
    printf("NATIVE_RUN_EXIT=%d HwmKiB=%ld WallMs=%lld\n",code,usage.ru_maxrss,elapsed);
    return code;
}
