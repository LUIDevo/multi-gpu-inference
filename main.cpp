#include <algorithm>
#include <cstdint>
#include <cstring>
#include <iostream>
#include <netinet/in.h>
#include <sys/socket.h>
#include <unistd.h>

using namespace std;

bool send_all(int socket, const uint8_t* data, size_t length) {
    size_t sent = 0;
    while (sent < length) {
        ssize_t count = send(socket, data + sent, length - sent, 0);
        if (count <= 0) return false;
        sent += static_cast<size_t>(count);
    }
    return true;
}

bool receive_exactly(int socket, uint8_t* data, size_t length) {
    size_t received = 0;
    while (received < length) {
        ssize_t count = recv(socket, data + received, length - received, 0);
        if (count <= 0) return false;
        received += static_cast<size_t>(count);
    }
    return true;
}

bool write_message(int socket, const float (&w)[3][4]) {
    uint8_t message[49] = {48};
    memcpy(message + 1, w, sizeof(w));
#if __BYTE_ORDER__ == __ORDER_BIG_ENDIAN__
    for (size_t i = 0; i < sizeof(w) / 2; ++i)
        swap(message[1 + i], message[4 - i]);
#endif
    return send_all(socket, message, sizeof(message));
}

bool read_message(int socket, float& value) {
    uint8_t message[5];
    if (!receive_exactly(socket, message, sizeof(message)) || message[0] != 4)
        return false;
#if __BYTE_ORDER__ == __ORDER_BIG_ENDIAN__
    for (size_t i = 0; i < sizeof(value) / 2; ++i)
        swap(message[1 + i], message[4 - i]);
#endif
    memcpy(&value, message + 1, sizeof(value));
    return true;
}

int main() {
    int clientSocket = socket(AF_INET, SOCK_STREAM, 0);
    if (clientSocket < 0) {
        perror("socket");
        return 1;
    }
		float w[3][4]={{1.2,1.1,0.9,0.4},{0.2,0.1,1.9,1.4},{0.4,1.3,1.2,3.1}};

    sockaddr_in serverAddress{};
    serverAddress.sin_family = AF_INET;
    serverAddress.sin_port = htons(8084);
    serverAddress.sin_addr.s_addr = htonl(INADDR_LOOPBACK);

    if (connect(clientSocket, reinterpret_cast<sockaddr*>(&serverAddress),
                sizeof(serverAddress)) < 0) {
        perror("connect");
        close(clientSocket);
        return 1;
    }

    if (!write_message(clientSocket, w)) {
        cerr << "Failed to send message\n";
        close(clientSocket);
        return 1;
    }

    float response;
    if (!read_message(clientSocket, response)) {
        cerr << "Failed to receive message\n";
        close(clientSocket);
        return 1;
    }
    cout << "Server sent: " << response << '\n';
    close(clientSocket);
    return 0;
}
