#define _POSIX_C_SOURCE 200809L
#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>

int main(void) {
    setenv("LD_LIBRARY_PATH", "/usr/trimui/lib:/usr/lib:/lib", 1);
    execl("/bin/busybox", "sh", "/test-init", (char *)0);
    perror("exec busybox");
    return 111;
}
