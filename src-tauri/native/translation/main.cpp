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
#include <vector>

#include "ctranslate2/translator.h"
#include "sentencepiece_processor.h"

namespace {
constexpr std::uint32_t max_request = 32 * 1024;
constexpr std::uint32_t max_reply = 256 * 1024;
constexpr std::size_t source_budget = 511;
constexpr std::string_view eos = "</s>";

bool watch_parent(std::string_view text) {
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
bool reply(bool success, std::string_view text = {}) {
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

bool sentence_end(const std::string& piece) {
    return piece.ends_with('.') || piece.ends_with('?') || piece.ends_with('!')
        || piece.ends_with("…");
}

std::size_t chunk_end(const std::vector<std::string>& pieces, std::size_t start) {
    const auto limit = start + source_budget;
    if (pieces.size() <= limit)
        return pieces.size();
    for (auto i = limit; i > start; --i)
        if (sentence_end(pieces[i - 1]))
            return i;
    for (auto i = limit; i > start; --i)
        if (pieces[i].starts_with("▁"))
            return i;
    return limit;
}

void require(bool condition) {
    if (!condition)
        throw std::runtime_error("Translation worker operation failed");
}

std::string translate(const std::string& text, const sentencepiece::SentencePieceProcessor& source,
                      const sentencepiece::SentencePieceProcessor& target, ctranslate2::Translator& engine) {
    std::vector<std::string> pieces;
    require(source.Encode(text, &pieces).ok() && !pieces.empty());

    ctranslate2::TranslationOptions options;
    options.beam_size = 4;
    options.max_input_length = source_budget + 1;
    options.max_decoding_length = 512;
    options.return_end_token = true;

    std::string result;
    for (std::size_t start = 0; start < pieces.size();) {
        const auto end = chunk_end(pieces, start);
        std::vector<std::string> chunk(pieces.begin() + start, pieces.begin() + end);
        chunk.emplace_back(eos);
        auto translations = engine.translate_batch({std::move(chunk)}, options);
        auto& hypothesis = translations.at(0).hypotheses.at(0);
        // A length-capped hypothesis without EOS must not yield a partial result.
        require(!hypothesis.empty() && hypothesis.back() == eos);
        hypothesis.pop_back();
        std::string part;
        require(target.Decode(hypothesis, &part).ok()
                && part.find_first_not_of(" \r\n\t") != std::string::npos);
        if (!result.empty())
            result += ' ';
        result += part;
        require(result.size() <= max_reply);
        start = end;
    }
    return result;
}
}

int main(int argc, char** argv) {
    if (argc != 2 || !watch_parent(argv[1]))
        return 2;
    _setmode(_fileno(stdin), _O_BINARY);
    _setmode(_fileno(stdout), _O_BINARY);
    std::cin.tie(nullptr);
    // Model files are relative to the working directory selected by the parent.
    try {
        sentencepiece::SentencePieceProcessor source, target;
        require(source.Load("source.spm").ok() && target.Load("target.spm").ok());
        ctranslate2::ReplicaPoolConfig pool;
        pool.num_threads_per_replica = 4;
        ctranslate2::Translator engine(".", ctranslate2::Device::CPU,
                                       ctranslate2::ComputeType::INT8, {0}, false, pool);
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
                if (!reply(true, translate(request, source, target, engine)))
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
