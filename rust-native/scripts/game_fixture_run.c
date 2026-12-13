#define _GNU_SOURCE
#include <errno.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/prctl.h>
#include <sys/resource.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>
#include "kernel49_filter.h"

static long long milliseconds(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return t.tv_sec * 1000LL + t.tv_nsec / 1000000;
}

static long field(const char *path, const char *key) {
    FILE *file = fopen(path, "r");
    char line[256]; long value = 0;
    if (!file) return 0;
    while (fgets(line, sizeof line, file)) {
        if (!strncmp(line, key, strlen(key))) { value = strtol(line+strlen(key), NULL, 10); break; }
    }
    fclose(file); return value;
}

int main(int argc, char **argv) {
    int filter49 = 0, guard_owns_ram = 0;
    while (argc > 1) {
        if (!strcmp(argv[1], "--kernel49")) filter49 = 1;
        else if (!strcmp(argv[1], "--guard-owns-ram")) guard_owns_ram = 1;
        else break;
        argv++; argc--;
    }
    if (argc < 3) return 64;
    /* Only the pinned production supervisor may own the low-RAM decision.
       The outer deadline still bounds a failed or hung supervisor. */
    if (guard_owns_ram && strcmp(argv[2], "/supervisor")) return 64;
    char *end;
    long seconds = strtol(argv[1], &end, 10);
    if (*end || seconds < 1 || seconds > 3600) return 64;
    setvbuf(stdout, NULL, _IOLBF, 0);
    if (guard_owns_ram) puts("GAME_FIXTURE_MEMORY_GUARD=production-supervisor-96MiB-2s");
    if (prctl(PR_SET_CHILD_SUBREAPER, 1)) return 71;
    pid_t parent = getpid();
    long long start = milliseconds(), next_sample = start;
    pid_t child = fork();
    if (child < 0) return 71;
    if (!child) {
        if (setpgid(0, 0) || prctl(PR_SET_PDEATHSIG, SIGKILL)) _exit(71);
        if (getppid() != parent) _exit(71);
        if (filter49) {
            if (kernel49_filter()) { perror("kernel49 seccomp"); _exit(77); }
            puts("GAME_FIXTURE_KERNEL49_FILTER=nr-ge291-ENOSYS");
        }
        execv(argv[2], argv + 2);
        perror("fixture exec");
        _exit(126);
    }
    setpgid(child, child);
    int status = 0, expired = 0, low_memory = 0;
    long long stop_at = 0, low_since = 0;
    struct rusage usage = {0};
    for (;;) {
        pid_t result = wait4(child, &status, WNOHANG, &usage);
        if (result == child) break;
        if (result < 0 && errno != EINTR) return 74;
        long long now = milliseconds();
        if (now >= next_sample) {
            char path[64];
            snprintf(path, sizeof path, "/proc/%d/status", child);
            printf("GAME_FIXTURE_RSS_KIB=%ld ELAPSED_MS=%lld AVAILABLE_KIB=%ld THREADS=%ld\n",
                field(path,"VmRSS:"),now-start,field("/proc/meminfo","MemAvailable:"),field(path,"Threads:"));
            next_sample = now + 10000;
        }
        long available = field("/proc/meminfo", "MemAvailable:");
        if (!guard_owns_ram && available > 0 && available < 98304) {
            if (!low_since) low_since = now;
            if (!stop_at && now-low_since >= 2000) {
                low_memory = 1; stop_at = now;
                printf("GAME_FIXTURE_LOW_MEMORY_STOP\n");
                kill(-child, SIGTERM);
            }
        } else low_since = 0;
        if (!stop_at && now-start >= seconds*1000LL) {
            expired = 1;
            stop_at = now;
            printf("GAME_FIXTURE_DEADLINE_REACHED\n");
            kill(-child, SIGTERM);
        }
        if (stop_at && now-stop_at >= 3000) kill(-child, SIGKILL);
        usleep(100000);
    }
    kill(-child, SIGKILL);
    while (waitpid(-1, NULL, 0) >= 0 || errno == EINTR) {}
    int code = low_memory ? 125 : expired ? 124 : WIFEXITED(status) ? WEXITSTATUS(status) : 128+WTERMSIG(status);
    printf("GAME_FIXTURE_EXIT=%d HWM_KIB=%ld WALL_MS=%lld\n", code, usage.ru_maxrss, milliseconds()-start);
    return code;
}
