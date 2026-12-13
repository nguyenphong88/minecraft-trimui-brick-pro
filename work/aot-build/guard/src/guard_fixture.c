#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/prctl.h>
#include <sys/stat.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

static void tick(void) { struct timespec t = {0, 50000000}; nanosleep(&t, NULL); }
static void record(const char *path, pid_t pid) { FILE *f = fopen(path, "w"); if (!f) exit(95); fprintf(f, "%d\n", pid); fclose(f); }
static pid_t recorded(const char *path) { FILE *f = fopen(path, "r"); int pid = 0; if (f) { (void)fscanf(f, "%d", &pid); fclose(f); } return pid; }
static int oom_score(void) { FILE *f=fopen("/proc/self/oom_score_adj","r"); int value=-9999; if (f) { (void)fscanf(f,"%d",&value);fclose(f); } return value; }
static int active(pid_t pid) {
    if (pid <= 1) return 0;
    char path[64], line[128]; snprintf(path, sizeof path, "/proc/%d/status", pid);
    FILE *f = fopen(path, "r"); if (!f) return 0;
    int result = 1;
    while (fgets(line, sizeof line, f)) if (!strncmp(line, "State:", 6) && strchr(line, 'Z')) result = 0;
    fclose(f); return result;
}
static int check(int ok, const char *label) {
    if (!ok) {
        printf("FAIL=%s errno=%d\n",label,errno);
        FILE *f=fopen("/app/logs/native.log","r");char line[1024];int count=0;
        if (f) { while (count++<120 && fgets(line,sizeof line,f)) fputs(line,stdout);fclose(f); }
        return 0;
    }
    printf("PASS=%s\n",label);return 1;
}
static int has(const char *path, const char *text) {
    FILE *f = fopen(path, "r"); if (!f) return 0;
    char line[1024]; int result = 0;
    while (fgets(line, sizeof line, f)) if (strstr(line, text)) result = 1;
    fclose(f); return result;
}
static void wait_ready(void) { for (int i = 0; i < 100 && !recorded("/app/actor.pid"); i++) tick(); }
static int wait_code(pid_t pid) { int s; while (waitpid(pid, &s, 0) < 0 && errno == EINTR) {} return WIFEXITED(s) ? WEXITSTATUS(s) : 128 + WTERMSIG(s); }
static pid_t run(const char *mode) {
    unlink("/app/actor.pid"); unlink("/app/descendant.pid");
    pid_t pid = fork();
    if (!pid) { execl("/brick-run", "/brick-run", "/app", "--", "/fixture", "actor", mode, NULL); _exit(126); }
    return pid;
}
int main(int argc, char **argv) {
    setvbuf(stdout, NULL, _IONBF, 0);
    int original_oom=oom_score();
    if (argc > 1 && !strcmp(argv[1], "legacy")) { signal(SIGTERM, SIG_IGN); for (;;) pause(); }
    if (argc > 1 && !strcmp(argv[1], "actor")) {
        const char *mode = argv[2];
        record("/app/actor.oom",oom_score());
        if (oom_score()!=500) return 96;
        puts("BRICK_AOT_TARGET_READY\nBRICK_EXEC_ADAPTER_READY\nBRICK_EXEC_REPLACING_LAUNCHER\nBRICK_GLFW_CONTEXT_READY");
        puts("java --accessToken FIXTUREONLYSECRET\n[account] FIXTUREONLYSECRET");
        for (int i = 0; i < 50000; i++) putchar('x'); putchar('\n');
        /* Signal readiness after the deliberate output flood, before control.
         * Otherwise a slow guest may spend the whole grace interval printing. */
        record("/app/actor.pid", getpid());
        if (!strcmp(mode, "normal")) return 23;
        if (!strcmp(mode, "descendant") || !strcmp(mode, "root-exits")) {
            pid_t child = fork();
            if (!child) { signal(SIGTERM, SIG_IGN); record("/app/descendant.pid", getpid()); for (;;) pause(); }
            for (int i = 0; i < 100 && !recorded("/app/descendant.pid"); i++) tick();
            if (!strcmp(mode, "root-exits")) return 23;
        }
        if (!strcmp(mode, "cooperate")) {
            char byte; int fd = atoi(getenv("BRICK_CONTROL_FD"));
            for (;;) { if (read(fd, &byte, 1) == 1 && byte == 'Q') return 0; tick(); }
        }
        signal(SIGTERM, SIG_IGN);
        for (;;) pause();
    }
    mkdir("/app", 0755); mkdir("/app/logs", 0755);
    if (argc > 1 && !strcmp(argv[1], "low")) {
        pid_t g = run("cooperate");
        if (!check(wait_code(g) == 0 && has("/app/logs/native.log", "StopReason=LowSystemMemory"), "low-memory-graceful-stop")) return 1;
        puts("LOW_MEMORY_ARM64_PASS"); return 0;
    }
    if (argc > 1 && !strcmp(argv[1], "java")) {
        unlink("/app/java8.pid");
        setenv("BRICK_HOLD", "1", 1);
        pid_t g = fork();
        if (!g) {
            execl("/brick-run", "/brick-run", "/app", "--", "/jre/bin/java", "-Xmx80m", "-XX:+UseSerialGC",
                  "-javaagent:/exec-agent.jar", "-cp", "/fixture25:/hmc.jar", "ExecFixture", NULL); _exit(126);
        }
        for (int i = 0; i < 1200 && !recorded("/app/java8.pid"); i++) tick();
        pid_t game = recorded("/app/java8.pid");
        if (!check(active(game), "java25-exec-java8-live")) { kill(g, SIGKILL); return 1; }
        kill(g, SIGKILL); wait_code(g);
        for (int i = 0; i < 100 && active(game); i++) tick();
        if (!check(!active(game), "java8-exec-parent-death")) return 1;
        unlink("/app/java8.pid"); unlink("/app/control-ok");
        g = fork();
        if (!g) {
            execl("/brick-run", "/brick-run", "/app", "--", "/jre/bin/java", "-Xmx80m", "-XX:+UseSerialGC",
                  "-javaagent:/exec-agent.jar", "-cp", "/fixture25:/hmc.jar", "ExecFixture", NULL); _exit(126);
        }
        for (int i = 0; i < 1200 && !recorded("/app/java8.pid"); i++) tick();
        kill(g, SIGTERM);
        if (!check(wait_code(g) == 0 && access("/app/control-ok", F_OK) == 0, "control-fd-survives-jvm-exec")) return 1;
        puts("JAVA_GUARD_ARM64_PASS"); return 0;
    }
    pid_t native = fork();
    if (!native) { execl("/app/bin/minecraft-native", "minecraft-native", "legacy", NULL); _exit(126); }
    pid_t foreign_native = fork();
    if (!foreign_native) { execl("/other/bin/minecraft-native", "minecraft-native", "legacy", NULL); _exit(126); }
    pid_t legacy = fork();
    if (!legacy) { execl("/app/runtime/java8/bin/java", "java", "legacy", NULL); _exit(126); }
    pid_t foreign = fork();
    if (!foreign) { execl("/other/runtime/java8/bin/java", "java", "legacy", NULL); _exit(126); }
    for (int i = 0; i < 5; i++) tick();
    pid_t guard = run("normal");
    if (!check(wait_code(guard) == 23, "exit-code")) return 1;
    if (!check(recorded("/app/actor.oom")==500 && oom_score()==original_oom &&
        has("/app/logs/native.log","Event=AppOomKillBiasReady"),"oom-bias-app-only")) return 1;
    if (!check(!active(legacy) && active(foreign), "legacy-cleanup-scoped-to-own-app")) return 1;
    wait_code(legacy); kill(foreign, SIGKILL); wait_code(foreign);
    if (!check(!active(native) && active(foreign_native), "native-orphan-cleanup-scoped-to-own-app")) return 1;
    wait_code(native); kill(foreign_native, SIGKILL); wait_code(foreign_native);
    if (!check(has("/app/logs/native.log", "Event=AotTargetVerified"), "native-event-filter")) return 1;
    if (!check(has("/app/logs/native.log", "AppGroupRemaining=0"), "normal-no-survivors")) return 1;
    if (!check(!has("/app/logs/native.log", "FIXTUREONLYSECRET"), "secret-filter")) return 1;
    if (!check(has("/app/logs/native.log", "Event=GameGraphicsContextReady"), "event-filter")) return 1;
    guard = run("root-exits"); wait_code(guard);
    if (!check(!active(recorded("/app/descendant.pid")), "root-exit-reaps-descendant")) return 1;
    guard = run("cooperate"); wait_ready();
    pid_t duplicate = fork();
    if (!duplicate) { execl("/brick-run", "/brick-run", "/app", "--", "/fixture", "actor", "normal", NULL); _exit(126); }
    if (!check(wait_code(duplicate) == 75, "duplicate-blocked")) return 1;
    if (!check(has("/app/logs/native.log", "ClientPid="), "duplicate-preserves-log")) return 1;
    kill(guard, SIGTERM);
    if (!check(wait_code(guard) == 0, "graceful-control-close")) return 1;
    guard = run("descendant"); wait_ready();
    for (int i = 0; i < 100 && !recorded("/app/descendant.pid"); i++) tick();
    pid_t actor = recorded("/app/actor.pid"), child = recorded("/app/descendant.pid");
    kill(guard, SIGKILL); wait_code(guard);
    for (int i = 0; i < 100 && (active(actor) || active(child)); i++) tick();
    if (!check(!active(actor) && !active(child), "supervisor-sigkill-cleans-group")) return 1;
    guard = run("descendant"); wait_ready();
    kill(guard, SIGTERM); wait_code(guard);
    if (!check(!active(recorded("/app/actor.pid")) && !active(recorded("/app/descendant.pid")), "hung-client-forced-stop")) return 1;
    guard = run("descendant"); wait_ready();
    pid_t ui = fork();
    if (!ui) { prctl(PR_SET_NAME, "MainUI"); for (;;) pause(); }
    int code = wait_code(guard); kill(ui, SIGKILL); wait_code(ui);
    if (!check(code == 137 && has("/app/logs/native.log", "StopReason=StockMenuReturned"), "stock-menu-stops-renderer")) return 1;
    if (!check(!active(recorded("/app/actor.pid")) && !active(recorded("/app/descendant.pid")), "stock-menu-no-survivors")) return 1;
    pid_t owner = fork();
    if (!owner) { pid_t g = run("descendant"); record("/app/guard.pid", g); wait_ready(); _exit(0); }
    wait_code(owner); guard = recorded("/app/guard.pid");
    for (int i = 0; i < 160 && active(guard); i++) tick();
    if (!check(!active(guard) && !active(recorded("/app/actor.pid")), "launcher-parent-death-cleanup")) return 1;
    puts("GUARD_ARM64_PASS"); return 0;
}
