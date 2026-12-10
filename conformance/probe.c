#include <stdio.h>
#include <unistd.h>
#include <fcntl.h>
#include <sys/socket.h>
#include <arpa/inet.h>
#include <sys/prctl.h>
#include <linux/seccomp.h>
#include <linux/filter.h>
#include <sys/syscall.h>
#include <stddef.h>
#include <errno.h>
int main(void){
 int fail=0; int fd=open("/etc/passwd",O_RDONLY); printf("host_path_denied=%d\n",fd<0); if(fd>=0){close(fd);fail++;}
 fd=open("/work/test",O_CREAT|O_WRONLY,0600); printf("allowed_write=%d\n",fd>=0); if(fd<0)fail++;else close(fd);
 struct sock_filter f[]={BPF_STMT(BPF_LD|BPF_W|BPF_ABS,offsetof(struct seccomp_data,nr)),BPF_JUMP(BPF_JMP|BPF_JEQ|BPF_K,SYS_socket,0,1),BPF_STMT(BPF_RET|BPF_K,SECCOMP_RET_ERRNO|EPERM),BPF_STMT(BPF_RET|BPF_K,SECCOMP_RET_ALLOW)};
 struct sock_fprog p={4,f}; if(prctl(PR_SET_NO_NEW_PRIVS,1,0,0,0)||prctl(PR_SET_SECCOMP,SECCOMP_MODE_FILTER,&p)){perror("seccomp");return 2;}
 fd=socket(AF_INET,SOCK_STREAM,0);printf("socket_denied=%d\n",fd<0&&errno==EPERM);if(fd>=0||errno!=EPERM)fail++;
 return fail?1:0;
}
