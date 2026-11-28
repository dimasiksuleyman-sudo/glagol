# G6. GigaAM v4 CTC ONNX INT8 на Windows

**Результат.** После прогрева v4 CTC ONNX на CPU обработала восемь записей с медианой RTF 0,0328. У v3 CTC в той же сессии RTF 0,0771 на CPU и 0,0336 через Vulkan. На 24 русских записях FLEURS v4 ONNX дала WER 3,77% против 3,37% у v3 CTC CPU. Этот выигрыш в скорости оправдывает CPU-пилот, если его отдельно выберут. Для рекомендации по умолчанию пока недостаточно данных о точности, холодной задержке и старых CPU.

## Среда и файлы

Windows 26H2 x64 (26300.9974), Ryzen 7 7730U с AVX2, встроенная Radeon, 4 потока, питание от сети, профиль Balanced. В лабораторном venv использованы Windows x64 wheels `sherpa-onnx==2.0.3`, `sherpa-onnx-core==2.0.3`, Python 3.12.10, NumPy 2.4.6. Нативная `onnxruntime.dll` сообщает версию 1.28.2. PyTorch в окружении отсутствует. В тесте выбран CPU execution provider, offline NeMo CTC, 16 кГц и 64 Mel-признака. [Интерфейс sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx/blob/v2.0.3/sherpa-onnx/python/sherpa_onnx/offline_recognizer.py) · [Рецепт автора экспорта](https://github.com/k2-fsa/sherpa-onnx/pull/4327)

| Файл | Байты | SHA-256 |
|---|---:|---|
| `model.int8.onnx` | 242080937 | `0f61ec8ca69517cb68e24531c5000053b80ab84cf7071cc294571edfae493462` |
| `tokens.txt` | 843 | `c6a37fab667d53c37e66835c90083808daa116c3993c5e93ce518b5a3896de6e` |

Хеши и размеры проверены после скачивания. Модель и токены взяты из MIT-экспорта `ai-babai/gigaam-v4-onnx` @ `d39e2a200f596315acef7003d246b65a73e9a327`. DLL ONNX Runtime и sherpa C API в wheel вместе занимают 22594560 байт. Это часть среды, а не размер установщика или архива поставки. [Закреплённые веса](https://huggingface.co/ai-babai/gigaam-v4-onnx/tree/d39e2a200f596315acef7003d246b65a73e9a327/ctc-e2e) · [Лицензия sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx/blob/v2.0.3/LICENSE)

## Качество

| Путь | З / П / В | WER, 504 слова | Правки знаков |
|---|---:|---:|---:|
| v3 CTC CPU, transcribe.cpp 0.2.3 (G3) | 12 / 3 / 2 | 3,37% | 13 |
| v3 CTC Vulkan, transcribe.cpp 0.2.3 (G3) | 11 / 3 / 2 | 3,17% | 13 |
| v4 CTC CPU, официальный PyTorch (G3) | 14 / 2 / 3 | 3,77% | 12 |
| **v4 CTC ONNX INT8 CPU** | **14 / 2 / 3** | **3,77%** | **15** |

З / П / В — замены, пропуски, вставки. Для ONNX против v3 CTC CPU парный 95%-й интервал разницы WER составляет −0,62…+1,53 п. п. По итоговому WER разница укладывается в неопределённость этого корпуса. Терминальный знак был в 23 из 24 выводов ONNX и в 24 из 24 у v3 CTC и официальной v4 CTC. Совпадение числа ошибок с PyTorch допускает отличия в отдельных фразах и пунктуации. [Корпус и правила сравнения G3](G3-results.md)

В отдельном наборе G2 ONNX сохранила дату, имя, точное время и сумму во всех трёх вариантах фразы с деталями, а также конец записи с паузами в 42,64 с. На смешанной фразе в английском названии появились кириллические буквы. На двух секундах нулей модель вернула «Н.». В Глаголе нулевой RMS отбрасывается перед распознаванием. [Контрольные записи](G2-corpus.md) · [Фильтр тишины](../../../src-tauri/src/dictation/pipeline.rs)

## Задержка и память

Все три прогона сделаны последовательно в этой сессии. Для каждого WAV один прогрев и три тёплых повтора на загруженной модели. Время в ячейках — медиана и диапазон в миллисекундах. RTF — медиана по восьми записям, исключены тишина и английский контроль. «Открытие» включает вызов загрузки модели в свежем процессе после импорта модулей. Кэш файлов ОС мог быть прогрет. Время от отпускания хоткея до вставки не измерялось.

| Путь | RTF | Команда 2,07 с | Детали 10,095 с | Длинная 42,64 с | Открытие, мс | Пик RAM процесса, МиБ |
|---|---:|---:|---:|---:|---:|---:|
| v3 CTC CPU | 0,0771 | 159 (156–174) | 774 (752–788) | 3455 (3447–3512) | 230 | 402 |
| v3 CTC Vulkan | 0,0336 | 101 (99–104) | 336 (321–346) | 1419 (1416–1425) | 253 | 388 |
| **v4 CTC ONNX INT8 CPU** | **0,0328** | **63 (62–63)** | **278 (272–285)** | **1484 (1433–1500)** | **1740** | **506** |

ONNX сократила тёплое время примерно в 2,35 раза по медиане RTF относительно v3 CTC CPU и вышла на уровень v3 CTC Vulkan. На коротком входе ONNX была быстрее обеих конфигураций, на 42,64 с Vulkan остался немного быстрее. Цена — около 1,5 с дополнительного открытия против v3 CTC CPU и около 104 МиБ дополнительного RAM. На машине без AVX2 прогон не выполнялся. Подключение к приложению и отдельный CPU-пилот выходят за пределы G6.

## Воспроизведение

Зафиксированные WAV и ссылки на исходные данные — в отчётах G2 и G3. Использовать имеющиеся `g2-corpus` и `g3-corpus` из G3. Хеши их манифестов — соответственно `c3e949e3f0bc70f513c6dd4dfc885d3fccc18d365f5a24ce9bb0ea6b389e2349` и `054fff0faf90dc24334702dc67e311a65c12059c27d8148d3c27bd91a403a30e`. Команды выполнять по очереди с проверкой кода возврата. Сверить загрузки с таблицей SHA-256 перед запуском.

```powershell
$d = Join-Path $env:TEMP 'glagol-gigaam-v4-g1'
$o = Join-Path $d 'onnx-ctc-int8'
New-Item -ItemType Directory -Force $o | Out-Null
$base = 'https://huggingface.co/ai-babai/gigaam-v4-onnx/resolve/d39e2a200f596315acef7003d246b65a73e9a327/ctc-e2e'
curl.exe -fL "$base/model.int8.onnx" -o "$o/model.int8.onnx"
curl.exe -fL "$base/tokens.txt" -o "$o/tokens.txt"
Get-FileHash "$o/model.int8.onnx","$o/tokens.txt"
python -m venv "$d/onnx-venv"
$p = "$d/onnx-venv/Scripts/python.exe"
& $p -m pip install sherpa-onnx==2.0.3 numpy==2.4.6
$probe = 'docs/workstreams/gigaam-v4/g2-probe.py'
$score = 'docs/workstreams/gigaam-v4/g3-eval.py'
$v3 = "$env:LOCALAPPDATA/app.glagol.desktop/speech_models"
$dll = "$v3/transcribe-native-windows-x86_64-cpu-vulkan/transcribe.dll"
$w3 = "$v3/gigaam-v3-e2e-ctc-Q8_0.gguf"
& $p $probe $d --repeats 3 onnx l-onnx-v4-ctc $o
& $p $probe $d --repeats 3 native l-onnx-v3-cpu 0.2.3 $dll $w3
& $p $probe $d --repeats 3 native l-onnx-v3-vk 0.2.3 $dll $w3 --backend vulkan
& $p $probe $d --corpus "$d/g3-corpus" onnx q-onnx-v4-ctc $o
& $p $score $d latency l-onnx-v3-cpu l-onnx-v3-vk l-onnx-v4-ctc
& $p $score $d quality q-v3-ctc q-v3-ctc-vk q-v4-ctc q-onnx-v4-ctc
```

Для последней команды сравнения использовать выходы качества G3. Полные результаты и повторы по отдельным WAV сохранены в `$d/g3-*-onnx-*.json`.
