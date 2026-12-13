#define _GNU_SOURCE
#include <errno.h>
#include <stdio.h>
#include <sys/syscall.h>
#include <unistd.h>

int main(void) {
    if (syscall(SYS_getpid) != getpid()) return 1;
    const long newer[] = {291, 293, 425, 435, 437, 439, 441, 449};
    for (unsigned int i=0;i<sizeof newer/sizeof newer[0];i++) {
        errno=0;
        if (syscall(newer[i],-1,0,0,0,0,0)!=-1 || errno!=ENOSYS) return 2;
    }
    FILE *file=fopen("/tmp/kernel49-file","w");
    if (!file || fputs("fixture",file)<0 || fclose(file)) return 3;
    puts("AARCH64_KERNEL49_ENOSYS_FILTER_AND_OLD_FILE_IO_PASS");
    return 0;
}
