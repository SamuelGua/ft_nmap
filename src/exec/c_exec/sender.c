#include <netinet/in.h>
#include <stdio.h>
#include <sys/socket.h>

int create_socket() {
	int new_socket = -1;
	int on = 1;

	if ((new_socket = socket(AF_INET, SOCK_RAW, IPPROTO_TCP)) < 0) {
        perror("socket failed");
        return -1;
    }

	if(setsockopt(new_socket, IPPROTO_IP, IP_HDRINCL, &on, sizeof(on)) < 0) {
		perror("setsockopt failed");
		return  -1;
	}
	return new_socket;
}

int send_packet(int fd, const unsigned char *packet, int len, unsigned int dst_ip) {
    struct sockaddr_in dst;

    dst.sin_family = AF_INET;
    dst.sin_port = 0;
    dst.sin_addr.s_addr = dst_ip;

    return sendto(fd, packet, len, 0, (struct sockaddr *)&dst, sizeof(dst));
}