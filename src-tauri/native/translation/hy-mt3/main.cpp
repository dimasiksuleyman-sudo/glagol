#include "../protocol.h"
#include "llama.h"

#include <memory>
#include <span>
#include <vector>

namespace {
using translation_worker::require;
constexpr int input_budget = 2048;
constexpr int output_budget = 2048;
constexpr const char* model_file = "Hy-MT3-1.8B-Q4_K_M.gguf";

class Translator {
public:
    Translator() : model_(load_model(), llama_model_free),
                   context_(load_context(model_.get()), llama_free),
                   vocab_(llama_model_get_vocab(model_.get())) {
        // Exactly one user message, as in the chat template of the pinned model.
        prefix_ = tokenize("<｜hy_begin▁of▁sentence｜><｜hy_User｜>", true);
        suffix_ = tokenize("<｜hy_Assistant｜>", true);
        require(prefix_.size() == 2 && suffix_.size() == 1);
    }

    std::string operator()(const std::string& text) {
        std::string content =
            "Translate the following text into English. Only output the translation.\n\n";
        content += text;
        // Treat special-token spellings in the dictation as ordinary text.
        auto tokens = prefix_;
        const auto input = tokenize(content, false);
        tokens.insert(tokens.end(), input.begin(), input.end());
        tokens.insert(tokens.end(), suffix_.begin(), suffix_.end());
        require(tokens.size() <= input_budget);

        llama_memory_clear(llama_get_memory(context_.get()), false);
        Batch batch(input_budget);
        decode(batch.data, tokens, 0);

        std::unique_ptr<llama_sampler, decltype(&llama_sampler_free)> sampler(
            llama_sampler_init_greedy(), llama_sampler_free);
        require(sampler != nullptr);
        std::string result;
        int position = static_cast<int>(tokens.size());
        for (int generated = 0; generated < output_budget; ++generated) {
            const auto token = llama_sampler_sample(sampler.get(), context_.get(), -1);
            if (llama_vocab_is_eog(vocab_, token)) {
                require(result.find_first_not_of(" \r\n\t") != std::string::npos);
                return result;
            }
            std::array<char, 1024> piece{};
            const int size = llama_token_to_piece(vocab_, token, piece.data(),
                                                 static_cast<int>(piece.size()), 0, false);
            require(size >= 0 && result.size() + size <= translation_worker::max_reply);
            result.append(piece.data(), size);
            decode(batch.data, std::span(&token, 1), position++);
        }
        // A length-capped generation must never be delivered as a full translation.
        require(false);
        return {};
    }

private:
    struct Batch {
        llama_batch data;
        explicit Batch(int count) : data(llama_batch_init(count, 0, 1)) {}
        ~Batch() { llama_batch_free(data); }
    };

    static llama_model* load_model() {
        llama_log_set([](ggml_log_level, const char*, void*) {}, nullptr);
        llama_backend_init();
        auto params = llama_model_default_params();
        params.n_gpu_layers = 0;
        auto* model = llama_model_load_from_file(model_file, params);
        require(model != nullptr);
        return model;
    }

    static llama_context* load_context(llama_model* model) {
        auto params = llama_context_default_params();
        params.n_ctx = input_budget + output_budget;
        params.n_batch = input_budget;
        params.n_ubatch = 256;
        params.n_threads = 4;
        params.n_threads_batch = 4;
        params.no_perf = true;
        auto* context = llama_init_from_model(model, params);
        require(context != nullptr);
        return context;
    }

    std::vector<llama_token> tokenize(std::string_view text, bool special) const {
        const auto length = static_cast<int>(text.size());
        const int count = -llama_tokenize(vocab_, text.data(), length, nullptr, 0, false, special);
        require(count > 0 && count <= input_budget);
        std::vector<llama_token> tokens(count);
        require(llama_tokenize(vocab_, text.data(), length, tokens.data(), count, false, special) == count);
        return tokens;
    }

    void decode(llama_batch& batch, std::span<const llama_token> tokens, int position) {
        batch.n_tokens = static_cast<int>(tokens.size());
        for (int i = 0; i < batch.n_tokens; ++i) {
            batch.token[i] = tokens[i];
            batch.pos[i] = position + i;
            batch.n_seq_id[i] = 1;
            batch.seq_id[i][0] = 0;
            batch.logits[i] = i == batch.n_tokens - 1;
        }
        require(llama_decode(context_.get(), batch) == 0);
    }

    std::unique_ptr<llama_model, decltype(&llama_model_free)> model_;
    std::unique_ptr<llama_context, decltype(&llama_free)> context_;
    const llama_vocab* vocab_;
    std::vector<llama_token> prefix_, suffix_;
};
}

int main(int argc, char** argv) {
    return translation_worker::run(argc, argv, [] { return Translator(); });
}
