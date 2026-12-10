#define _GNU_SOURCE
#include <sys/wait.h>
#include <sys/resource.h>
#include <time.h>
#include <unistd.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <errno.h>
#include <fcntl.h>
static volatile sig_atomic_t child;
static void timeout(int s){(void)s;if(child>0)kill(-child,SIGKILL);}
static long long ns(void){struct timespec t;if(clock_gettime(CLOCK_MONOTONIC,&t))exit(125);return (long long)t.tv_sec*1000000000+t.tv_nsec;}
int main(int argc,char **argv){
 if(argc<4)return 125;
 int out=open(argv[1],O_WRONLY|O_CREAT|O_TRUNC,0600),err=open(argv[2],O_WRONLY|O_CREAT|O_TRUNC,0600);if(out<0||err<0)return 125;
 struct sigaction sa={0};sa.sa_handler=timeout;sigaction(SIGALRM,&sa,0);
 long long start=ns();pid_t p=fork();if(p<0)return 125;
 if(!p){setpgid(0,0);if(dup2(out,1)<0||dup2(err,2)<0)_exit(125);close(out);close(err);execv(argv[3],argv+3);_exit(127);}
 child=p;setpgid(p,p);close(out);close(err);alarm(10);int st;struct rusage r;pid_t w;do{w=wait4(p,&st,0,&r);}while(w<0&&errno==EINTR);long long elapsed=ns()-start;alarm(0);child=0;if(w<0)return 125;
 printf("{\"ns\":%lld,\"rss_bytes\":%lld,\"exit\":%d}\n",elapsed,(long long)r.ru_maxrss*1024,WIFEXITED(st)?WEXITSTATUS(st):128+WTERMSIG(st));return 0;
}
