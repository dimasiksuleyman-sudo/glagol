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

## 2026-11-28T21:53:05.9923583Z — G1 взят в работу

Codex, ветка codex/gigaam-v4-g1. База: scope local, SHA a6bcd91 (локальный план), основана на scope main, SHA 34b7943a8c9195aabbb11ab420a87c018f4fe463. Пользователь выбрал ветку плана и поручил только G1. Claim был свободен. Следующий результат — матрица артефактов и путь запуска на Windows.

## 2026-11-28T22:00:12.6613255Z — G1: RNN-T запущена на CPU, Vulkan требует SDK

Собран CLI и DLL из 4d860cd81b0b4cf89973d14e6a42d8891ca47f81 (scope local в отдельном клоне). Модель и публичный WAV загружены отдельно от данных приложения. Нативная v4 E2E RNN-T вывела 288 байт UTF-8. В DLL есть 17 нужных Глаголу экспортов, размер параметров загрузки вырос с 24 до 32 байт. Конфигурация Vulkan завершилась кодом 1: Could NOT find Vulkan (missing: Vulkan_LIBRARY Vulkan_INCLUDE_DIR glslc). Сверены исходники v0.5.1 и метаданные весов. Команды и хеши — в G1-windows.md. Проверка CTC через официальный CPU-рантайм продолжается.

## 2026-11-28T22:02:17.5050727Z — G1 завершён, далее G2

Windows x64 26H2 (26300.9974), Ryzen 7 7730U и встроенная Radeon. Корень запуска — репозиторий. Переменная `$d` в командах — `%TEMP%\glagol-gigaam-v4-g1`, `$c` — CMake 4.2.3 из `$d/tools/cmake/data/bin/cmake.exe`. Весам и сборке выделен этот отдельный каталог.

| Проверка | Код | Решающая строка или результат |
|---|---:|---|
| Ручная сверка источников, лицензий и метаданных LFS с каталогом | manual | Хеши обеих v3 совпадают с каталогом. На диске также сверены архив 0.2.3, модель v3 CTC, v4 RNN-T Q8_0 и оба Safetensors официальной CTC (model и VAD). |
| CMake configure CPU по рецепту G1, MSVC 19.44.35228.0 и SDK 10.0.18362.0 | 0 | transcribe install: 0.4.1 shared=ON backends: cpu |
| `& $c --build "$d/build-cpu" --config Release --target transcribe-cli --parallel 4` | 0 | transcribe-cli.vcxproj → transcribe-cli.exe |
| `& "$d/build-cpu/bin/Release/transcribe-cli.exe" -m "$d/gigaam-v4-e2e-rnnt-Q8_0.gguf" --backend cpu --threads 4 -o "$d/v4-rnnt-cpu.txt" "$d/example.wav"` | 0 | backend: CPU, name: GigaAM v4 E2E-RNN-T, выходной файл 288 байт |
| `dumpbin /exports` и `dumpbin /headers` на собранной transcribe.dll | 0 | найдены все 17 используемых transcribe_* экспортов, 8664 machine (x64) |
| Python 3.12.10, ctypes: запрос `transcribe_abi_struct_size` для ID 0, 1, 5, 13 | 0 | 0.2.3: [24, 24, 24, 64], порт: [32, 24, 24, 64]. В двух дочерних процессах. Первая попытка в одном процессе вернула WinError 127 на второй DLL (код 1). |
| `& "$d/ref/Scripts/python.exe" "$d/run-ctc.py" "$d/official-ctc" "$d/example.wav"` | 0 | Official CTC E2E UTF-8 bytes: 290. Python 3.12.10, PyTorch 2.9.1+cpu, Transformers 4.57.6. |
| CMake configure Vulkan с теми же параметрами и `-DTRANSCRIBE_VULKAN=ON` | 1 | Could NOT find Vulkan (missing: Vulkan_LIBRARY Vulkan_INCLUDE_DIR glslc). Тест инференса Vulkan — NOT_RUN. |
| `pnpm runbook:test` (Node v24.19.0, pnpm 12.4.1) | 0 | pass 53, fail 0 |

Граница результата — два запуска в отдельных процессах на одном публичном WAV и статическая сверка кандидатов. Текст распознавания в evidence не записан. Следующий шаг — повторить v3 и проверить эквивалентность доступных вариантов v4 на фиксированных записях. Ссылки и команды в [карте G1](G1-windows.md). Claim освобождён.

При закрытии шага первый `pnpm runbook:check` вернул код 1: время проверки содержало семь дробных знаков, а схема допускает три. Записи приведены к миллисекундам. Повторный `pnpm context:refresh` — код 0, context-status write: OK. `pnpm runbook:check` — код 0, runbook-check OK (30 series).

## 2026-11-28T22:04:42.927Z — G2 взят в работу

Codex, ветка codex/gigaam-v4-g2. База scope local SHA a6bcd91, scope main SHA 34b7943a8c9195aabbb11ab420a87c018f4fe463. Локальные правки G1 перенесены в рабочем дереве без коммита. Claim был свободен. Далее: один неизменяемый корпус на CPU для v3 и v4.

## 2026-11-28T22:12:48.267Z — G2 завершён, далее G3

Windows x64 26H2 (26300.9974), Ryzen 7 7730U, CPU, 4 потока, Python 3.12.10, NumPy 2.4.6. Запуск из корня репо. `$d`, `$p`, `$probe`, `$dll` и `$v3` определены в [рецепте G2](G2-corpus.md).

| Команда или процедура | Код | Решающая строка |
|---|---:|---|
| `& $p $probe $d fixtures` | 0 | 10 WAV и manifest.json, в том числе long-pauses 42,64 с |
| `& $p $probe $d native v3-ctc 0.2.3 $dll "$v3/gigaam-v3-e2e-ctc-Q8_0.gguf"` | 0 | v3-ctc: 10 clips, 0 clips with errors |
| `& $p $probe $d native v3-rnnt 0.2.3 $dll "$d/gigaam-v3-e2e-rnnt-Q8_0.gguf"` | 0 | v3-rnnt: 10 clips, 0 clips with errors |
| `& $p $probe $d native v4-q8 0.4.1 "$d/build-cpu/bin/Release/transcribe.dll" "$d/gigaam-v4-e2e-rnnt-Q8_0.gguf"` | 0 | v4-q8: 10 clips, 0 clips with errors |
| `& $p $probe $d official v4-ctc "$d/official-ctc"` | 0 | v4-ctc: 10 clips, 0 clips with errors |
| `& $p $probe $d official v4-reference "$d/official-rnnt"` | 0 | v4-reference: 10 clips, 0 clips with errors |
| `& $p $probe $d compare v4-q8 v4-reference` | 0 | Exact E2E matches: 9/10, Different clips: mixed |
| Ручная сверка суммы, даты, времени, знаков, регистра, концов длинных фраз и тишины | manual | Сохранено окончание обеих длинных записей. v4 RNN-T пустая на тишине. v4 CTC выдаёт букву. На пути диктовки срабатывает входной фильтр RMS, по коду. |
| Сверка слов с FLEURS test.tsv по закреплённым ссылкам, Python 3.12.10 | 0 | Обе русские записи: 0 правок у всех путей. Английская: 10 у v3 CTC, 12 у v3 RNN-T, по 1 у путей v4. |
| `pnpm runbook:test`, Node v24.19.0 / pnpm 12.4.1 | 0 | pass 53, fail 0 |

Форматированный вывод проверен по синтетическим фразам и публичным FLEURS. В нативной v4 RNN-T изменена одна буква в транслитерации на mixed. Эталонная v4 RNN-T тоже транслитерирует название. Нативная v4 CTC и Vulkan в G2 BLOCKED, условия повторной проверки — нативный порт CTC и Vulkan SDK соответственно. Прогоны использовали прямой вызов движка или официального Python API, вставка через хоткей и скорость по плану позже. G3 может использовать сохранённые WAV и добавлять новые записи. Claim освобождён.

Для итогового состояния `pnpm context:refresh` — код 0, context-status write: OK. `pnpm runbook:check` — код 0, runbook-check OK (30 series).

## 2026-11-28T22:35:58.970Z — G3 взят в работу

Codex, ветка codex/gigaam-v4-g3. Локальные правки G1 и G2 сохранены в рабочем дереве поверх scope local SHA a6bcd91. Claim был свободен. Сравниваются качество и задержка на фиксированных входах, начиная с CPU.

## 2026-11-28T22:48:14.842Z — G3: результаты по качеству, начаты замеры задержки

Корпус FLEURS ru_ru test проверен по исходным SHA-256. Первый прогон выявил ошибку подготовки: чтение float WAV сразу как int16 округляло амплитуду почти до нуля. Тот результат отброшен. Исправлена нормализация float → PCM16, добавлена проверка сигнала и пересобран манифест. Пять повторных прогонов по 24 WAV завершились с кодом 0. По 504 эталонным словам: v3 CTC 17 правок, v3 RNN-T 14, v3 CTC на новом движке 17, v4 RNN-T 18, v4 CTC 19. Интервалы разницы для v4 пересекают ноль.

Временный SDK 1.4.309.0 извлечён из Authenticode-подписанного пакета LunarG без запуска установщика. Повторная конфигурация с SPIRV-Headers_DIR и сборка AVX2 CPU/Vulkan завершились с кодом 0. CLI и DLL готовы. Прогоны задержки запускаются последовательно после окончания сборки и проверки качества.

## 2026-11-28T22:55:31.166Z — G3 завершён, пилот закрыт

Прогоны из корня репозитория на Windows 26H2 x64 (26300.9974), Ryzen 7 7730U (AVX2), 4 потока, встроенная AMD Radeon, Vulkan0, драйвер Windows 31.0.21924.7001. Питание от сети, Balanced. Python 3.12.10, NumPy 2.4.6, PyTorch 2.9.1+cpu, Transformers 4.57.6. Для порта — MSVC 19.44.35228.0, CMake 4.2.3 и Vulkan SDK 1.4.309.0. Параметры команд — в [отчёте G3](G3-results.md).

| Команда или процедура | Код | Результат |
|---|---:|---|
| `& $p $score $d prepare` после нормализации | 0 | FLEURS ru_ru: 24 clips, 313.74s, манифест SHA-256 054fff0faf90dc24334702dc67e311a65c12059c27d8148d3c27bd91a403a30e |
| `& $p $score $d quality q-v3-ctc q-v3-rnnt q-v3-ctc-new q-v4-rnnt q-v4-ctc` | 0 | 504 слова, WER 3,373 / 2,778 / 3,373 / 3,571 / 3,770 процента |
| `& $p $score $d quality q-v3-ctc-vk q-v4-rnnt-vk` | 0 | WER 3,175 / 3,770 процента. Обе модели на Vulkan0 |
| `& "$d/run-g3-latency.ps1" $d` (последовательность команд из отчёта, `--repeats 3`) | 0 у всех 9 прогонов | 10 WAV на путь, без ошибок. Медиана RTF по 8 WAV: CPU 0,0759 → 0,0862, Vulkan0 0,0337 → 0,0628 при переходе v3 CTC → v4 RNN-T. |
| Отдельные запуски `q-v3-ctc-vk` и `q-v4-rnnt-vk` с опросом `Win32_PerfFormattedData_GPUPerformanceCounters_GPUProcessMemory` | 0 | v3 21102592 dedicated / 289116160 shared байт. v4 59285504 / 272297984 байт. Наблюдавшиеся максимумы. |
| Ручное решение по таблицам качества, задержки и памяти | manual | Для русской диктовки выбран прежний v3 CTC. В проверенной v4 RNN-T нет выигрыша по ошибкам, задержка больше на CPU и Vulkan. Официальная v4 CTC имеет преимущество на длинном CPU-входе, но требует другого рантайма и уступает на коротком входе. |
| `pnpm runbook:test`, Node v24.19.0 / pnpm 12.4.1 | 0 | pass 53, fail 0 |

Старый ПК без AVX2 и задержка от хоткея до вставки — NOT_RUN. Сборки проверены как лабораторные DLL. По условию плана G4 и G5 отменены для текущих кандидатов. Серия закрыта, claim снят. Остальные выбранные серии продолжаются по своим NEXT. Отчёт доступен в истории STATUS.

Первый гейт закрытия выявил несовместимость статуса серии done с отменёнными шагами (код 1, done series has cancelled steps). Для серии установлен терминальный cancelled, G1–G3 остаются done. Повторный `pnpm context:refresh` — код 0, context-status write: OK. `pnpm runbook:check` — код 0, runbook-check OK (30 series).

## 2026-11-28T23:08:40.481Z — G6 взят в работу

Codex, ветка codex/gigaam-v4-g6, база scope local SHA a6bcd91. Локальные материалы G1–G3 перенесены в рабочем дереве. По просьбе пользователя серия открыта для отдельного кандидата v4 CTC ONNX INT8. Claim был свободен. Следующий результат — запуск sherpa-onnx и сопоставление с v3 CTC на корпусах G2 и G3.

## 2026-11-28T23:14:10.726Z — G6 завершён

Из корня репозитория, Windows 26H2 x64 (26300.9974), Ryzen 7 7730U, 4 потока, питание от сети и Balanced. Python 3.12.10, NumPy 2.4.6, sherpa-onnx/core 2.0.3, ONNX Runtime 1.28.2. Закреплены два файла экспорта, сверены SHA-256 и размеры с опубликованными значениями. Параметры переменных и commands — в [отчёте G6](G6-onnx.md).

| Команда или процедура | Код | Результат |
|---|---:|---|
| `& $p -m pip install sherpa-onnx==2.0.3 numpy==2.4.6`, `& $p -m pip check` | 0 | Windows x64 wheels 2.0.3, No broken requirements found |
| `& $p $probe $d --repeats 3 onnx l-onnx-v4-ctc $o` | 0 | 10 clips, 0 clips with errors, CPU |
| `& $p $probe $d --repeats 3 native l-onnx-v3-cpu 0.2.3 $dll $w3` | 0 | 10 clips, 0 clips with errors, CPU |
| `& $p $probe $d --repeats 3 native l-onnx-v3-vk 0.2.3 $dll $w3 --backend vulkan` | 0 | 10 clips, 0 clips with errors, Vulkan0 |
| `& $p $probe $d --corpus "$d/g3-corpus" onnx q-onnx-v4-ctc $o` | 0 | 24 clips, 0 clips with errors |
| `& $p $score $d latency l-onnx-v3-cpu l-onnx-v3-vk l-onnx-v4-ctc` | 0 | RTF 0,0771 / 0,0336 / 0,0328, ONNX open 1739,7 мс, пик RAM 505,9 МиБ |
| `& $p $score $d quality q-v3-ctc q-v3-ctc-vk q-v4-ctc q-onnx-v4-ctc` | 0 | WER ONNX 3,77% (19 / 504), v3 CTC CPU 3,37% (17 / 504, G3) |
| `& $p $probe $d compare v4-q8 v4-reference` | 0 | Exact E2E matches: 9/10, Different clips: mixed. Формат G2 по-прежнему читается. |
| `pnpm runbook:test`, Node v24.19.0 и pnpm 12.4.1 | 0 | pass 53, fail 0 |

Первый запуск отчёта latency в venv ONNX выявил лишний импорт soundfile. Импорт перенесён в prepare, который декодирует исходный набор. Повторный расчёт в venv ONNX прошёл. Корпуса и эталонные результаты G3 проверены и переиспользованы.

Граница результата — лабораторный запуск CPU, 24 аудио для WER и 10 для контрольного прогона. Старый ПК без AVX2, интеграция и хоткей — NOT_RUN. ONNX существенно сокращает тёплую задержку на CPU при близком WER, подходит для отдельно согласованного пилота. Предыдущие G4/G5 относятся к завершённому исследованию GGUF. G6 закрыт, claim освобождён.

Для итогового состояния `pnpm context:refresh` — код 0, context-status write: OK. `pnpm runbook:check` — код 0, runbook-check OK (30 series).

## 2026-11-28T23:19:38.128Z — G7 взят в работу

Codex, ветка codex/gigaam-v4-g7. База scope local SHA a6bcd91 с локальными материалами G1–G6 в рабочем дереве. Claim был свободен. Пилот по явному выбору пользователя, G8 — отдельное ручное наблюдение в течение двух дней.

## 2026-11-28T23:34:31.236Z — G7: сборка NSIS и первый нативный запуск

Доступен отдельный выбор GigaAM v4 CTC ONNX. Используются проверенные DLL из Windows wheel, изолированный worker, поддержка возврата на v3, помощь RU/EN и локальные события с model, backend и временем до вставки. Размер C ABI config 624 байта, offsets 40/104/112/120/528/536 сверены с c-api.h sherpa-onnx на MSVC x64.

`pnpm tauri build` — код 0, I18N PASS (533 keys), Vite собрал frontend, создан NSIS. Сборка в текущем дереве, без коммита и публикации. Копия для пилота `src-tauri/target/release/bundle/nsis/Glagol_0.7.0_ONNX-pilot_x64-setup.exe`: 10803289 байт, SHA-256 be6138ebb390185cf52ae52c5494240df2dfd407eb8562d85beb8ba6b46888eb. `glagol.exe`: 34153984 байт, SHA-256 2b5141878746f055cc1e640d692f4fc7b84e59ebef0788c3dc5953d207f90f41.

Проверка фактического release EXE через скрытый worker и синтетический WAV: код 0, PACKAGED EXE ONNX IPC PASS: ready, accept, decode, clean exit. Установленный Glagol 0.7.0 был открыт, тест выполнялся отдельным процессом, установка пилота пока не выполнялась. Дальше — полные Rust-тесты и smoke через провайдер приложения.

## 2026-11-28T23:36:29.305Z — G7 завершён, далее G8

Windows 26H2 x64, Ryzen 7 7730U, Rust 1.98.1/MSVC, Node v24.19.0, pnpm 12.4.1. Команды из корня репозитория. Штатная установка сохранена. Пробная сборка, последовательность ручной проверки и фильтр событий описаны в [инструкции G7](G7-pilot.md).

| Проверка | Код | Решающая строка или итог |
|---|---:|---|
| `cargo fmt --manifest-path src-tauri/Cargo.toml --check` | 0 | проверка формата прошла |
| `cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | 0 | Finished dev profile |
| `cargo test --locked --manifest-path src-tauri/Cargo.toml` | 0 | 465 passed, 0 failed, 7 ignored |
| `cargo test --locked --manifest-path src-tauri/Cargo.toml native_onnx_pilot_process -- --ignored --nocapture` | 0 | ONNX PILOT NATIVE PASS: pinned wheel, IPC, tail, warm reuse, worker failure and recovery. Через LocalProvider также сохранён конец WAV. Измерения 1937/2145/2123 мс на 42,64 с, через debug-родителя и release worker, только граница IPC/распознавания. |
| `cargo test --locked --manifest-path src-tauri/Cargo.toml native_gigaam_smoke -- --ignored` | 0 | v3 CTC и RNN-T на публичном WAV, 1 passed |
| `cargo test --locked --manifest-path src-tauri/Cargo.toml native_moonshine_streaming_process -- --ignored` | 0 | 1 passed, release worker и синтетическая английская речь, два размера блока, тишина и восстановление |
| `pnpm exec tsc --noEmit` | 0 | типы проверены |
| `pnpm tauri build` (внутри pnpm build) | 0 | Glagol 0.7.0 versions match, I18N PASS: 533 keys, Finished 1 bundle |
| `pnpm runbook:test` | 0 | pass 53, fail 0 |

Первый TypeScript-прогон нашёл отсутствовавший значок новой темы в Help. После добавления темы в раздел диктовки точечная проверка и сборка прошли. Rust-тесты используют проверенные закреплённые артефакты. Ручной микрофон, установка, результаты вставки глазами и наблюдение за два дня — NOT_RUN. G8 pending, claim освобождён.

Закрытие G7: `pnpm context:refresh` — код 0, context-status write: OK. `pnpm runbook:check` — код 0, runbook-check OK (30 series).

## 2026-11-28T23:47:42.922Z — G8: живая проверка и решение пользователя

Codex, ветка codex/gigaam-v4-g9. База scope local, SHA a6bcd91, с локальными материалами G1–G7 поверх scope main, SHA 34b7943a8c9195aabbb11ab420a87c018f4fe463. Пользователь проверил ONNX живой диктовкой и сообщил, что видит корректные запятые и оценивает качество выше v3. Пользователь одобрил выпуск этой версии по результату своей проверки. Текст диктовки в evidence не записан.

Ручное наблюдение подтверждает оценку пользователя на его фразах. Сведения о тесте обоих хоткеев, вставке во внешнее окно, двухдневной статистике и ПК без AVX2 отсутствуют. Двухдневный сбор не удерживает выпуск после прямого решения пользователя. Для выпуска ONNX остаётся отдельной выбираемой CPU-моделью.

## 2026-11-28T23:47:42.922Z — начат G9

Готовится 0.8.0, поскольку выпуск добавляет новый выбираемый движок. В main уже вошли GL-016 и GL-017. Последний публичный релиз v0.7.0 сверён через GitHub. Подписывающий файл по пути ранбука есть, пароль в среде отсутствует.

## 2026-11-28T23:59:47.026Z — G9: обратная связь и подготовка второй сборки

Первая сборка 0.8.0 (scope local, SHA 255c9b07f9fd3d8975924da779af60cdd6e003d2) ушла на проверку в PR #64. `pnpm tauri build` с Node v24.19.0 и pnpm 12.4.1 на Windows 26H2 x64 дал код 0 и `Finished 1 bundle`. Эта сборка предшествует изменениям справки и озвучки. Первая попытка открыть окно подписи остановилась до запроса пароля, потому что Windows PowerShell 5.1 не нашёл `Get-FileHash`. Временный скрипт теперь использует SHA-256 из .NET. При подстановке неверного хэша `powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File sign.ps1` завершился с кодом 1 и `Installer SHA-256 changed. Signing stopped.`

По просьбе пользователя тема «Переключить модель диктовки» открывает список моделей через «Показать». Подготовка озвучки сообщает, что может занять некоторое время. Правила вывода старых моделей описаны в серии model-watch. Выбранная модель сохраняется, v3 остаётся доступна, в том числе для Vulkan.

| Проверка | Код | Результат |
|---|---:|---|
| `pnpm exec tsc --noEmit` | 0 | типы проверены |
| `node scripts/i18n-check.mjs` | 0 | I18N PASS: 533 keys |
| `node check-ui.cjs` из временной папки UI-прогона, Chromium, Vite, имитация Tauri IPC | 0 | ru/en PASS: Help steps, Show opened Manage models, variable TTS wait. Установка и нативный Tauri здесь не проверялись. |
| `pnpm release:test` | 0 | 4 passed, 0 failed |
| `pnpm runbook:test` | 0 | 53 passed, 0 failed |

В техническом логе пилота на этом компьютере 8 совпадений по `local dictation result` для GigaAM v4 ONNX, все с исходом `Pasted`, release_to_text_ms от 515 до 1983. Записи подтверждают исходы вставки без разбивки по хоткеям и окнам. Содержимое диктовки в журнал не переносилось.

## 2026-11-29T00:03:40.992Z — G9: установщик пересобран и подписан

Локальный кандидат собран из чистого дерева (scope local, SHA 307782695d0c0ebfc644594417162bf99e5fe21b). `pnpm tauri build` — код 0, `Finished 1 bundle`, Windows 26H2 x64, Rust 1.98.1 MSVC, Node v24.19.0, pnpm 12.4.1. Версия release EXE — 0.8.0. NSIS: 10799596 байт, SHA-256 cbcc518c0b53314ba2ef6d575b94025a8e0ac22e9c56928ef4aa108028edfaf4.

`onnx-venv/Scripts/python.exe pilot-exe-smoke.py` на синтетическом WAV — код 0, `PACKAGED EXE ONNX IPC PASS: ready, accept, decode, clean exit`. Проверен локальный release EXE без установки. `verify-assets.ps1` — код 0, `Updater signature verified against the public key in tauri.conf.json`. `pnpm release:assets --notes-file docs/releases/v0.8.0.notes.txt` — код 0, созданы latest.json и SHA256SUMS.txt. Повторный `verify-assets.ps1` подтвердил SHA-256, подпись, версию, два Windows x64 URL и совпадение двуязычных заметок.

В PR #64 Windows CI для этого SHA ещё шёл. Следующий шаг — зелёный CI, сверка дерева после слияния, выпуск с проверенными артефактами и проверка ответа публичного endpoint обновлений. Чистая установка и автообновление установленного экземпляра — NOT_RUN.

## 2026-11-29T00:21:57.840Z — G9: опубликован Glagol 0.8.0

Точный кандидат scope local, SHA 307782695d0c0ebfc644594417162bf99e5fe21b. `gh run watch 46204248913 --exit-status --interval 25` — код 0, `Quality gates (Windows)`, success. Пройдены runbook tests, проверка контекста, TypeScript, fmt, clippy, Rust-тесты и NSIS. [Прогон CI](https://github.com/dimasiksuleyman-sudo/glagol/actions/runs/46204248913).

[PR #64](https://github.com/dimasiksuleyman-sudo/glagol/pull/64) слит в main по распоряжению пользователя. Scope main и release: SHA 6641b7e9b9885a31ae8e8c0d70eab0d1d87cdab2, тег v0.8.0. `git rev-parse` подтвердил одно дерево 70e7ef65e58030b31cebaafd2e36cff919c4f43a у merge и кандидата. `gh api repos/dimasiksuleyman-sudo/glagol/readme` — код 0, корневой README с main имеет уже проверенный blob 42e132472482fe2a1bcd45351c45c28bb56f2ed5. В README доступны обе языковые версии описания GigaAM v4 и ссылка на актуальный выпуск.

`node check-built-ui.cjs` из временного каталога, Chromium, `vite preview` и имитация Tauri IPC — код 0. RU/EN: `PASS: Help steps, Show opened Manage models, variable TTS wait`. Проверен интерфейс из production bundle, без запуска нативного окна.

[Выпуск v0.8.0](https://github.com/dimasiksuleyman-sudo/glagol/releases/tag/v0.8.0) опубликован latest. `gh api repos/dimasiksuleyman-sudo/glagol/releases/latest`, `git fetch` тега, `curl.exe` публичного latest.json, установщика и SHA256SUMS.txt, затем `verify-assets.ps1` — коды 0. Ответ endpoint программы содержит версию 0.8.0, оба Windows x64 URL, подпись и неизменённые заметки RU/EN. Скачанный установщик: 10799596 байт, SHA-256 cbcc518c0b53314ba2ef6d575b94025a8e0ac22e9c56928ef4aa108028edfaf4. Решающая строка `Updater signature verified against the public key in tauri.conf.json`.

Чистая установка, установка автообновления предыдущим экземпляром, ручная сверка обоих хоткеев в двух окнах и двухдневная статистика остаются NOT_RUN. G9 завершён, claim снят. Серия терминальна с сохранённой отменой G4/G5, выбранные параллельные серии продолжают работу.
