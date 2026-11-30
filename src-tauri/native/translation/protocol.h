#pragma once
#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
#include <windows.h>
#include <fcntl.h>
#include <io.h>

#include <array>
#include <charconv>
#include <cstdint>
#include <iostream>
#include <stdexcept>
#include <string>
#include <string_view>
#include <thread>

namespace translation_worker {
inline constexpr std::uint32_t max_request = 32 * 1024;
inline constexpr std::uint32_t max_reply = 256 * 1024;

inline bool watch_parent(std::string_view text) {
    DWORD pid = 0;
    const auto [end, error] = std::from_chars(text.data(), text.data() + text.size(), pid);
    if (error != std::errc{} || end != text.data() + text.size() || pid == 0)
        return false;
    HANDLE parent = OpenProcess(SYNCHRONIZE, FALSE, pid);
    if (!parent)
        return false;
    std::thread([parent] {
        WaitForSingleObject(parent, INFINITE);
        CloseHandle(parent);
        TerminateProcess(GetCurrentProcess(), 0);
    }).detach();
    return true;
}

// Request: 32-bit little-endian byte count followed by UTF-8. Zero closes the worker.
// Reply: one status byte, then the same framing. Successful startup sends an empty reply.
inline bool reply(bool success, std::string_view text = {}) {
    if (text.size() > max_reply)
        return false;
    const auto size = static_cast<std::uint32_t>(text.size());
    const std::array<unsigned char, 5> header{
        static_cast<unsigned char>(success ? 0 : 1),
        static_cast<unsigned char>(size), static_cast<unsigned char>(size >> 8),
        static_cast<unsigned char>(size >> 16), static_cast<unsigned char>(size >> 24)};
    std::cout.write(reinterpret_cast<const char*>(header.data()), header.size());
    if (!text.empty())
        std::cout.write(text.data(), text.size());
    return static_cast<bool>(std::cout.flush());
}

inline void require(bool condition) {
    if (!condition)
        throw std::runtime_error("Translation worker operation failed");
}

template <typename CreateTranslator>
int run(int argc, char** argv, CreateTranslator create_translator) {
    if (argc != 2 || !watch_parent(argv[1]))
        return 2;
    _setmode(_fileno(stdin), _O_BINARY);
    _setmode(_fileno(stdout), _O_BINARY);
    std::cin.tie(nullptr);
    try {
        auto translate = create_translator();
        if (!reply(true))
            return 3;
        std::array<unsigned char, 4> header{};
        while (std::cin.read(reinterpret_cast<char*>(header.data()), header.size())) {
            const auto size = std::uint32_t(header[0]) | std::uint32_t(header[1]) << 8
                | std::uint32_t(header[2]) << 16 | std::uint32_t(header[3]) << 24;
            if (size == 0)
                return 0;
            if (size > max_request)
                return 4;
            std::string request(size, '\0');
            if (!std::cin.read(request.data(), size))
                return 4;
            try {
                if (!reply(true, translate(request)))
                    return 3;
            } catch (...) {
                // IPC errors contain no source text, partial output, paths or upstream messages.
                if (!reply(false))
                    return 3;
            }
        }
        return std::cin.gcount() == 0 ? 0 : 4;
    } catch (...) {
        reply(false);
        return 1;
    }
}
}
