#define _GNU_SOURCE
#include <sys/prctl.h>
#include <sys/wait.h>
#include <sys/file.h>
#include <sys/resource.h>
#include <fcntl.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>
#include <errno.h>
static volatile sig_atomic_t stopping;
static void stop(int s){(void)s;stopping=1;}
static long long now_ms(void){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return (long long)t.tv_sec*1000+t.tv_nsec/1000000;}
static long available(void){FILE*f=fopen("/proc/meminfo","r");if(!f)return -1;char line[256];long n=-1;while(fgets(line,sizeof line,f))if(sscanf(line,"MemAvailable: %ld kB",&n)==1)break;fclose(f);return n;}
int main(int argc,char**argv){
 if(argc<2)return 64;setvbuf(stdout,NULL,_IOLBF,0);setvbuf(stderr,NULL,_IOLBF,0);
 const char*lockname=getenv("BRICKRUST_LOCK");if(!lockname)lockname="data/session.lock";
 int lock=open(lockname,O_CREAT|O_RDWR|O_CLOEXEC,0600);if(lock<0){perror("supervisor lock");return 72;}if(flock(lock,LOCK_EX|LOCK_NB)){fprintf(stderr,"BRICKRUST_ALREADY_RUNNING\n");return 73;}
 struct rlimit core={0,0};setrlimit(RLIMIT_CORE,&core);if(prctl(PR_SET_CHILD_SUBREAPER,1)){perror("subreaper");return 74;}
 signal(SIGTERM,stop);signal(SIGINT,stop);pid_t parent=getpid();pid_t child=fork();if(child<0)return 75;
 if(child==0){signal(SIGTERM,SIG_DFL);signal(SIGINT,SIG_DFL);if(setpgid(0,0)||prctl(PR_SET_PDEATHSIG,SIGKILL)||getppid()!=parent)_exit(76);FILE*f=fopen("/proc/self/oom_score_adj","w");if(f){fputs("400\n",f);fclose(f);}execv(argv[1],argv+1);perror("game exec");_exit(127);}
 setpgid(child,child);long long low=0,quit_at=0;int status=0,memory_stop=0;
 for(;;){pid_t done=waitpid(child,&status,WNOHANG);if(done==child)break;if(done<0&&errno!=EINTR){status=1<<8;break;}
  long long t=now_ms();long kb=available();if(kb>0&&kb<98304){if(!low)low=t;if(t-low>=2000&&!quit_at){memory_stop=1;stopping=1;fprintf(stderr,"BRICKRUST_LOW_MEMORY_STOP available_kib=%ld\n",kb);}}else low=0;
  if(stopping&&!quit_at){quit_at=t;kill(-child,SIGTERM);}if(quit_at&&t-quit_at>=3000)kill(-child,SIGKILL);usleep(100000);
 }
 kill(-child,SIGKILL);long long until=now_ms()+2000;int reaped=0;
 while(now_ms()<until){pid_t n=waitpid(-1,NULL,WNOHANG);if(n>0){reaped++;continue;}if(n<0&&errno==ECHILD)break;usleep(10000);}
 int rc=memory_stop?125:WIFEXITED(status)?WEXITSTATUS(status):128+WTERMSIG(status);
 fprintf(stderr,"BRICKRUST_SUPERVISOR_EXIT=%d REAPED=%d\n",rc,reaped);close(lock);return rc;
}
