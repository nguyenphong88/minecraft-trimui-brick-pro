/* Own the app process group and its output. Never persist Java command lines. */
#define _GNU_SOURCE
#include <ctype.h>
#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <linux/input.h>
#include <poll.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/file.h>
#include <sys/ioctl.h>
#include <sys/klog.h>
#include <sys/prctl.h>
#include <sys/stat.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

static volatile sig_atomic_t interrupted;
static void on_signal(int sig) { interrupted = sig; }
static uint64_t ms(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (uint64_t)t.tv_sec * 1000 + t.tv_nsec / 1000000;
}
static void pause_ms(int n) { (void)poll(NULL, 0, n); }
static int pathcat(char *out, const char *app, const char *suffix) {
    return snprintf(out, PATH_MAX, "%s%s", app, suffix) < PATH_MAX;
}
static unsigned long field(const char *path, const char *key) {
    FILE *f = fopen(path, "r");
    if (!f) return 0;
    char line[256]; unsigned long result = 0;
    while (fgets(line, sizeof line, f)) {
        if (!strncmp(line, key, strlen(key))) { result = strtoul(line + strlen(key), NULL, 10); break; }
    }
    fclose(f); return result;
}
static long oom_count(void) {
    FILE *f = fopen("/proc/vmstat", "r");
    char line[128];
    if (f) {
        while (fgets(line, sizeof line, f)) {
            if (!strncmp(line, "oom_kill ", 9)) { long result = strtol(line + 9, NULL, 10); fclose(f); return result; }
        }
        fclose(f);
    }
    int length = klogctl(10, NULL, 0);
    if (length <= 0 || length > 4194304) return -1;
    char *buffer = calloc((size_t)length + 1, 1);
    if (!buffer) return -1;
    int n = klogctl(3, buffer, length);
    long count = 0;
    if (n < 0) count = -1;
    else for (char *p = buffer; (p = strstr(p, "Out of memory: ")); p++) {
        if (!strncmp(p + 15, "Kill process ", 13) || !strncmp(p + 15, "Killed process ", 15)) count++;
    }
    free(buffer); return count;
}
static void print_oom(const char *stage) {
    long count = oom_count();
    if (count < 0) fprintf(stderr, "KernelOom%s=unavailable\n", stage);
    else fprintf(stderr, "KernelOom%s=%ld\n", stage, count);
}
static int mainui_alive(void) {
    DIR *dir = opendir("/proc");
    if (!dir) return 0;
    struct dirent *entry; int alive = 0;
    while ((entry = readdir(dir))) {
        if (!isdigit((unsigned char)entry->d_name[0])) continue;
        char path[PATH_MAX], name[64];
        snprintf(path, sizeof path, "/proc/%s/comm", entry->d_name);
        FILE *f = fopen(path, "r");
        if (!f) continue;
        if (fgets(name, sizeof name, f) && !strcmp(name, "MainUI\n")) alive = 1;
        fclose(f); if (alive) break;
    }
    closedir(dir); return alive;
}
static int owned_runtime(pid_t pid, const char *app) {
    char link[64], exe[PATH_MAX], java8[PATH_MAX], java25[PATH_MAX], native[PATH_MAX];
    snprintf(link, sizeof link, "/proc/%d/exe", pid);
    ssize_t n = readlink(link, exe, sizeof exe - 1);
    if (n < 0) return 0;
    exe[n] = 0;
    if (!pathcat(java8, app, "/runtime/java8/bin/java") ||
        !pathcat(java25, app, "/runtime/java25/bin/java") ||
        !pathcat(native, app, "/bin/minecraft-native")) return 0;
    return !strcmp(exe, java8) || !strcmp(exe, java25) || !strcmp(exe, native);
}
static void clean_legacy(const char *app) {
    DIR *dir = opendir("/proc");
    if (!dir) return;
    struct dirent *entry;
    while ((entry = readdir(dir))) {
        pid_t pid = (pid_t)strtol(entry->d_name, NULL, 10);
        if (pid <= 1 || !owned_runtime(pid, app)) continue;
        fprintf(stderr, "LegacyOrphanPid=%d\n", pid);
        kill(pid, SIGTERM);
        uint64_t end = ms() + 2000;
        while (owned_runtime(pid, app) && ms() < end) pause_ms(50);
        if (owned_runtime(pid, app)) kill(pid, SIGKILL);
    }
    closedir(dir);
}

struct rule { const char *needle, *label; int seen; };
static struct rule rules[] = {
    {"BRICK_OOM_BIAS_READY", "AppOomKillBiasReady", 0},
    {"BRICK_OOM_BIAS_UNAVAILABLE", "AppOomKillBiasUnavailable", 0},
    {"BRICK_AOT_TARGET_READY", "AotTargetVerified", 0},
    {"MissingReflectionRegistrationError", "AotReflectionMetadataError", 0},
    {"MissingJNIRegistrationError", "AotJniMetadataError", 0},
    {"BRICK_AOT_RESOURCES_READY", "AotResourcesReady", 0},
    {"Unsupported scheme resource:", "AotResourceSchemeError", 0},
    {"JNA: Problems loading core IDs", "AotJnaInitializationError", 0},
    {"Cloneable type java.util.BitSet has no clone method", "AotDfuCloneMetadataError", 0},
    {"BRICK_EXEC_ADAPTER_READY", "LauncherExecReady", 0},
    {"BRICK_EXEC_REPLACING_LAUNCHER", "LauncherExecTransitionStarted", 0},
    {"BRICK_SDL_VIDEO=", "GameSdlOpen", 0},
    {"BRICK_GL4ES_INITIALIZED", "GameGl4esInitialized", 0},
    {"BRICK_GLFW_CONTEXT_READY", "GameGraphicsContextReady", 0},
    {"BRICK_CONTROLLER_READY", "GameControllerReady", 0},
    {"Backend library: LWJGL", "MinecraftLwjglLoaded", 0},
    {"Reloading ResourceManager", "MinecraftResourceReload", 0},
    {"OpenAL initialized", "MinecraftAudioReady", 0},
    {"Sound engine started", "MinecraftSoundEngineReady", 0},
    {"textures/atlas/", "MinecraftTextureAtlasCreated", 0},
    {"Starting integrated minecraft server", "MinecraftWorldStarting", 0},
    {"Stopping!", "MinecraftStopping", 0},
    {"No account for a purchased copy", "MinecraftOwnershipOrSessionUnavailable", 0},
    {"AuthenticationException", "MicrosoftAuthError", 0},
    {"Failed to refresh", "MicrosoftAuthError", 0},
    {"UnsupportedClassVersionError", "JavaVersionOrOptionsError", 0},
    {"Unrecognized VM option", "JavaVersionOrOptionsError", 0},
    {"UnsatisfiedLinkError", "NativeLibraryError", 0},
    {"GLIBC_", "NativeLibraryError", 0},
    {"OutOfMemoryError", "MemoryAllocationError", 0},
    {"Cannot allocate memory", "MemoryAllocationError", 0},
    {"SIGSEGV", "NativeCrash", 0},
    {"A fatal error has been detected", "NativeCrash", 0},
    {"Exception in thread", "JavaException", 0},
    {"Caused by:", "JavaException", 0},
    {"Failed to launch", "ClientStartupError", 0},
    {"Could not compile", "GraphicsShaderError", 0},
    {"Framebuffer is incomplete", "OpenGLOrFramebufferError", 0},
};
static void filtered_line(const char *line) {
    static const char *safe[] = {"LaunchRevision=", "Mode=Native ARM64", "Target=TG4040", "Kernel=Linux ",
        "Phase=", "CachedSessionMode=", "MemAvailableKiB=", "Game=1.16.5", "NativeClient=AOT-ELF-ARM64", "Heap=", "LauncherHeap=",
        "MicrosoftLoginRequested", "MicrosoftLoginCompleted:", "MicrosoftLoginIncomplete;",
        "ArchMismatch", "MissingExecutable=", "MissingData=", "InsufficientAvailableRAM", "UnmeasuredMemory"};
    for (size_t i = 0; i < sizeof safe / sizeof safe[0]; i++) {
        if (!strncmp(line, safe[i], strlen(safe[i]))) { fprintf(stderr, "%.*s\n", 256, line); break; }
    }
    for (size_t i = 0; i < sizeof rules / sizeof rules[0]; i++) {
        if (!rules[i].seen && strstr(line, rules[i].needle)) {
            rules[i].seen = 1;
            fprintf(stderr, "Event=%s\n", rules[i].label);
        }
    }
    /* Only the backend can write this fixed diagnostic record. No account data. */
    const char *meta = strstr(line, "BRICK_GPU_INFO=");
    if (meta) {
        fputs("GpuInfo=", stderr);
        for (int i = 15; meta[i] && i < 240; i++) {
            unsigned char c = (unsigned char)meta[i];
            if (isalnum(c) || strchr(" ._-/():=,", c)) fputc(c, stderr);
        }
        fputc('\n', stderr);
    }
}
static char output_line[16384];
static size_t output_used;
static void drain_output(int fd) {
    char chunk[8192]; ssize_t n;
    int budget = 32; /* Bound work so a noisy child cannot starve the watchdog. */
    while (budget-- && (n = read(fd, chunk, sizeof chunk)) > 0) {
        for (ssize_t i = 0; i < n; i++) {
            if (chunk[i] == '\n' || output_used == sizeof output_line - 1) {
                output_line[output_used] = 0; filtered_line(output_line); output_used = 0;
            }
            if (chunk[i] != '\n') output_line[output_used++] = chunk[i];
        }
    }
}
static int rescue_device(void) {
    for (int i = 0; i < 32; i++) {
        char path[64], name[128] = {0};
        snprintf(path, sizeof path, "/dev/input/event%d", i);
        int fd = open(path, O_RDONLY | O_NONBLOCK | O_CLOEXEC);
        if (fd < 0) continue;
        if (ioctl(fd, EVIOCGNAME(sizeof name), name) >= 0 && !strcmp(name, "TRIMUI Player1")) return fd;
        close(fd);
    }
    return -1;
}
static int rescue_pressed(int fd) {
    unsigned char keys[(KEY_MAX + 8) / 8] = {0};
    if (fd < 0 || ioctl(fd, EVIOCGKEY(sizeof keys), keys) < 0) return 0;
    return (keys[BTN_SELECT / 8] & (1u << (BTN_SELECT % 8))) &&
           (keys[BTN_START / 8] & (1u << (BTN_START % 8)));
}
static unsigned long long cpu_ticks(pid_t pid) {
    char path[64], buffer[1024];
    snprintf(path, sizeof path, "/proc/%d/stat", pid);
    FILE *f = fopen(path, "r"); if (!f) return 0;
    char *line = fgets(buffer, sizeof buffer, f); fclose(f);
    if (!line) return 0;
    char *p = strrchr(buffer, ')'); if (!p) return 0;
    char *save = NULL, *part = strtok_r(p + 1, " ", &save);
    unsigned long long result = 0;
    for (int index = 3; part; index++, part = strtok_r(NULL, " ", &save)) {
        if (index == 14 || index == 15) result += strtoull(part, NULL, 10);
        if (index >= 15) break;
    }
    return result;
}
static void memory_sample(FILE *log, uint64_t elapsed, pid_t pid) {
    char path[64];
    snprintf(path, sizeof path, "/proc/%d/status", pid);
    fprintf(log, "ElapsedMs=%llu Pid=%d MemAvailableKiB=%lu SwapFreeKiB=%lu RssKiB=%lu HwmKiB=%lu Threads=%lu CpuKHz=%lu CpuTicks=%llu ClockTicksPerSecond=%ld TempMilliC=%lu\n",
        (unsigned long long)elapsed, pid, field("/proc/meminfo", "MemAvailable:"),
        field("/proc/meminfo", "SwapFree:"), field(path, "VmRSS:"), field(path, "VmHWM:"),
        field(path, "Threads:"), field("/sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq", ""),
        cpu_ticks(pid), sysconf(_SC_CLK_TCK), field("/sys/class/thermal/thermal_zone0/temp", ""));
    fflush(log);
}
/* A separate session survives a SIGKILL of the foreground supervisor. EOF means
 * its parent is gone, so only this app's isolated child group is terminated. */
static void watchdog(int fd, pid_t group) {
    setsid();
    signal(SIGTERM, on_signal); signal(SIGINT, on_signal); signal(SIGHUP, on_signal);
    char byte;
    for (;;) {
        struct pollfd p = {fd, POLLIN | POLLHUP, 0};
        int result = poll(&p, 1, 100);
        if (interrupted || (result > 0 && read(fd, &byte, 1) <= 0)) {
            kill(-group, SIGKILL); close(fd); _exit(0);
        }
    }
}
int main(int argc, char **argv) {
    setvbuf(stderr, NULL, _IONBF, 0);
    if (argc < 4 || strcmp(argv[2], "--")) return 64;
    char app[PATH_MAX];
    if (!realpath(argv[1], app)) return 66;
    unsigned long long hash = 14695981039346656037ULL;
    for (const unsigned char *p = (const unsigned char *)app; *p; p++) hash = (hash ^ *p) * 1099511628211ULL;
    char lockpath[128];
    snprintf(lockpath, sizeof lockpath, "/tmp/minecraft-brick-%llx.lock", hash);
    int lock = open(lockpath, O_CREAT | O_RDWR | O_CLOEXEC | O_NOFOLLOW, 0600);
    if (lock < 0 || flock(lock, LOCK_EX | LOCK_NB)) { fprintf(stderr, "AlreadyRunningOrLockError\n"); return 75; }
    char path[PATH_MAX];
    if (!pathcat(path, app, "/logs")) return 73;
    if (mkdir(path, 0755) && errno != EEXIST) return 73;
    if (!pathcat(path, app, "/logs/native.log")) return 73;
    char previous_path[PATH_MAX];
    const char *logs[] = {"native", "memory", "performance"};
    for (size_t i = 0; i < sizeof logs / sizeof logs[0]; i++) {
        if (snprintf(path, sizeof path, "%s/logs/%s.log", app, logs[i]) >= PATH_MAX ||
            snprintf(previous_path, sizeof previous_path, "%s/logs/%s.previous.log", app, logs[i]) >= PATH_MAX) return 73;
        (void)rename(path, previous_path);
    }
    if (!pathcat(path, app, "/logs/native.log")) return 73;
    int log = open(path, O_WRONLY | O_CREAT | O_TRUNC | O_CLOEXEC | O_NOFOLLOW, 0600);
    if (log < 0) return 73;
    dup2(log, STDOUT_FILENO); dup2(log, STDERR_FILENO); close(log);
    fprintf(stderr, "SupervisorRevision=owned-group-aot-r2\n");
    print_oom("Before");
    clean_legacy(app);
    if (prctl(PR_SET_CHILD_SUBREAPER, 1)) return 70;
    pid_t parent = getppid();
    signal(SIGTERM, on_signal); signal(SIGINT, on_signal); signal(SIGHUP, on_signal); signal(SIGPIPE, SIG_IGN);
    if (prctl(PR_SET_PDEATHSIG, SIGTERM) || getppid() != parent) return 70;
    int stream[2], control[2], life[2];
    if (pipe2(stream, O_CLOEXEC) || pipe2(control, O_CLOEXEC) || pipe2(life, O_CLOEXEC)) return 71;
    int rescue = rescue_device();
    if (!pathcat(path, app, "/logs/memory.log")) return 73;
    FILE *memory = fopen(path, "w");
    if (!memory) return 73;
    fcntl(fileno(memory), F_SETFD, FD_CLOEXEC);
    int ui_was_absent = !mainui_alive();
    pid_t supervisor = getpid();
    pid_t child = fork();
    if (child < 0) return 71;
    if (!child) {
        setpgid(0, 0);
        signal(SIGTERM, SIG_DFL); signal(SIGINT, SIG_DFL); signal(SIGHUP, SIG_DFL);
        if (prctl(PR_SET_PDEATHSIG, SIGKILL) || getppid() != supervisor) _exit(70);
        dup2(stream[1], STDOUT_FILENO); dup2(stream[1], STDERR_FILENO);
        /* Bias only this app branch, inherited by exec and its children.
         * Keep the supervisor/watchdog and Stock processes at their own score. */
        int oom_fd = open("/proc/self/oom_score_adj", O_WRONLY | O_CLOEXEC);
        int oom_ready = oom_fd >= 0 && write(oom_fd, "500\n", 4) == 4;
        if (oom_fd >= 0) close(oom_fd);
        dprintf(STDERR_FILENO, "%s\n", oom_ready ? "BRICK_OOM_BIAS_READY" : "BRICK_OOM_BIAS_UNAVAILABLE");
        close(stream[0]); close(stream[1]); close(control[1]); close(life[0]); close(life[1]);
        close(lock); if (rescue >= 0) close(rescue);
        fcntl(control[0], F_SETFD, 0);
        fcntl(control[0], F_SETFL, O_NONBLOCK);
        char fd[32]; snprintf(fd, sizeof fd, "%d", control[0]); setenv("BRICK_CONTROL_FD", fd, 1);
        execv(argv[3], argv + 3); _exit(126);
    }
    setpgid(child, child);
    close(stream[1]); close(control[0]);
    fcntl(stream[0], F_SETFL, O_NONBLOCK);
    pid_t guard = fork();
    if (guard < 0) { kill(-child, SIGKILL); waitpid(child, NULL, 0); return 71; }
    if (!guard) {
        close(lock); close(life[1]); close(stream[0]); close(control[1]);
        fclose(memory); if (rescue >= 0) close(rescue);
        watchdog(life[0], child); _exit(0);
    }
    close(life[0]);
    uint64_t start = ms(), next_sample = 0, rescue_since = 0, low_since = 0, stopping = 0;
    int term_sent = 0, kill_sent = 0, status = 0, exited = 0;
    const char *reason = NULL;
    fprintf(stderr, "SupervisorPid=%d\nClientPid=%d\nRescueInputAvailable=%d\nRunMonotonicMs=%llu\n", getpid(), child, rescue >= 0, (unsigned long long)start);
    while (!exited) {
        uint64_t now = ms();
        drain_output(stream[0]);
        pid_t result = waitpid(child, &status, WNOHANG);
        if (result == child) { exited = 1; break; }
        if (result < 0 && errno != EINTR) { status = 1 << 8; break; }
        if (!reason && interrupted) reason = "SupervisorSignal";
        if (!reason && getppid() != parent) reason = "ParentGone";
        if (rescue_pressed(rescue)) {
            if (!rescue_since) rescue_since = now;
            if (!reason && now - rescue_since >= 2000) reason = "StartSelectHeld";
        } else rescue_since = 0;
        if (now >= next_sample) {
            memory_sample(memory, now - start, child);
            unsigned long available = field("/proc/meminfo", "MemAvailable:");
            if (available && available < 98304) {
                if (!low_since) low_since = now;
                if (!reason && now - low_since >= 2000) reason = "LowSystemMemory";
            } else low_since = 0;
            int ui = mainui_alive();
            if (!ui) ui_was_absent = 1;
            if (!reason && ui && ui_was_absent) reason = "StockMenuReturned";
            next_sample = now + 1000;
        }
        if (reason && !stopping) {
            stopping = now;
            fprintf(stderr, "StopReason=%s\n", reason);
            if (!strcmp(reason, "StockMenuReturned")) {
                kill(-child, SIGKILL); kill_sent = 1;
            } else { (void)write(control[1], "Q", 1); }
        }
        if (stopping && !term_sent && now - stopping >= 3000) { kill(-child, SIGTERM); term_sent = 1; }
        if (stopping && !kill_sent && now - stopping >= 5000) { kill(-child, SIGKILL); kill_sent = 1; }
        struct pollfd p = {stream[0], POLLIN, 0}; poll(&p, 1, 50);
    }
    /* Reap any remaining group members before returning the framebuffer to MainUI. */
    kill(-child, SIGTERM);
    uint64_t deadline = ms() + 1000;
    while (ms() < deadline && kill(-child, 0) == 0) {
        while (waitpid(-child, NULL, WNOHANG) > 0) { }
        pause_ms(20);
    }
    kill(-child, SIGKILL);
    deadline = ms() + 1000;
    while (ms() < deadline) {
        while (waitpid(-child, NULL, WNOHANG) > 0) { }
        if (kill(-child, 0) && errno == ESRCH) break;
        pause_ms(20);
    }
    drain_output(stream[0]);
    if (output_used) { output_line[output_used] = 0; filtered_line(output_line); }
    close(control[1]); close(stream[0]); close(life[1]);
    waitpid(guard, NULL, 0);
    int remaining = kill(-child, 0) == 0;
    fclose(memory); if (rescue >= 0) close(rescue);
    int code = WIFEXITED(status) ? WEXITSTATUS(status) : WIFSIGNALED(status) ? 128 + WTERMSIG(status) : 74;
    print_oom("After");
    fprintf(stderr, "ClientExit=%d\nAppGroupRemaining=%d\n", code, remaining);
    close(lock);
    return remaining ? 74 : code;
}
