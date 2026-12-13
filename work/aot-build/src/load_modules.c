#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <sys/syscall.h>
#include <unistd.h>

int main(int argc,char **argv) {
    for(int i=1;i<argc;i++) {
        int fd=open(argv[i],O_RDONLY|O_CLOEXEC);
        if(fd<0){perror("module open");return 66;}
        int result=(int)syscall(SYS_finit_module,fd,"",0);
        int error=errno;close(fd);
        if(result && error!=EEXIST){errno=error;perror("module load");return 70;}
    }
    return 0;
}
