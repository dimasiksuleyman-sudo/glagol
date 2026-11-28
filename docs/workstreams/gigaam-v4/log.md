# Журнал GigaAM v4

## 2026-11-28 — план передан на G1

Codex, ветка `codex/gigaam-v4-plan`, база `scope: main`, `sha: 34b7943a8c9195aabbb11ab420a87c018f4fe463`. Пользователь поручил подготовить план и локальный коммит. Оформлены шаги G1–G5, сравнение с v3 CTC и условия выбора модели. G1 pending, claim свободен.

Источники для G1:

- Официальные карточки весов и режимы запуска: [GigaAM-v4](https://huggingface.co/ai-sage/GigaAM-v4), [GigaAM Multilingual v2](https://huggingface.co/ai-sage/GigaAM-Multilingual-v2), [исходники и лицензия](https://github.com/salute-developers/GigaAM).
- [Предложение №279](https://github.com/handy-computer/transcribe.cpp/issues/279) в transcribe.cpp открыто при подготовке плана. Автор предлагает [порт RNN-T](https://github.com/70sh1/transcribe.cpp/tree/gigaam-v4) и [GGUF](https://huggingface.co/70sh1/gigaam-v4-e2e-rnnt-gguf). Исходная ревизия прототипа из обсуждения: `4d860cd81b0b4cf89973d14e6a42d8891ca47f81`. Сообщения о сторонних прогонах не подтверждают работу в Windows-сборке Глагола.
- Установленный выбор v3 и измерения на Windows описаны в [dictation-speed](../dictation-speed/log.md). Замеры v4, сборка движка и ручная проверка в этой работе — NOT_RUN. Следующий исполнитель начинает со сверки текущих источников и таблицы G1.

### Проверка плана перед локальным коммитом

Windows x64, PowerShell, Node v24.19.0, pnpm 12.4.1, каталог запуска — корень репозитория.

| Команда | Код | Результат |
|---|---:|---|
| `pnpm context:refresh` | 0 | context-status write: OK |
| `pnpm runbook:test` | 0 | pass 53, fail 0 |
| `pnpm runbook:check` | 0 | runbook-check OK (30 series) |

Проверка относится к документации и учёту серии. Дальнейшие результаты G1–G5 добавлять следующими датированными записями.
