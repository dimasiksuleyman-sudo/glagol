# T1. Комплект OPUS-MT для локального импорта

На этом ПК готовый каталог находится в `%LOCALAPPDATA%\GlagolDev\dictation-translation-t1\model-int8`. В нём семь файлов общим размером **246 029 797 байт**. Это веса, словарь, токенизаторы и сведения об авторстве. Размер среды выполнения считается отдельно. Для T2 использовать раздел `payload` [манифеста](T1-artifacts.json) как список разрешённых имён, размеров и SHA-256. Каталог можно перенести на другой ПК и проверить по тому же манифесту. Файлы модели хранятся вне Git.

## Что именно было запущено

| Параметр | Наблюдение |
|---|---|
| ОС и процессор | Windows 11 Home x64, сборка 26300, Ryzen 7 7730U |
| Вычисление | CTranslate2 4.9.1, CPU, запрошено INT8, фактически `int8_float32`, один экземпляр, 4 потока |
| Источник | Helsinki-NLP/opus-mt-tc-big-zle-en, ревизия `09a40f722d6d8b76aaad6fe51a06c914622a13d1`, входные веса safetensors 477 829 130 байт |
| Офлайн-проверка | Отдельный Windows AppContainer с нулём сетевых capabilities. В том же процессе перед переводом попытка TCP-соединения вернула 10013 (WSAEACCES). Embedded Python 3.12.10, отдельный набор библиотек без Torch и Transformers. |
| Загрузка модели и двух токенизаторов | 352,6 мс после импорта библиотек и проверки хэшей |
| Первый / второй вызов | 171,1 / 134,7 мс. Одна синтетическая фраза дважды, один процесс. Замер включает токенизацию, декодирование и сборку строки. |
| Пиковый working set | 308 563 968 байт за весь процесс проверки, включая Python и чтение файлов |
| Технический результат | Оба ответа непустые и кодируются в UTF-8. Семантику оценивает пользователь. |

Эти замеры охватывают перевод короткой строки. Время распознавания, запуска будущего worker, реакции на хоткей и вставки в приложение измеряется при интеграции. Для опубликованных x86-64 сборок CTranslate2 авторы указывают минимум SSE 4.1 с выбором оптимизаций под CPU. Фактический INT8 и загрузку всех зависимостей на старом ПК без AVX2 предстоит проверить. [Поддержка CPU](https://opennmt.net/CTranslate2/hardware_support.html)

## Воспроизведение на Windows x64

Из корня репозитория в PowerShell. Нужны Python 3.12 x64 (проверен 3.12.10), curl.exe и сеть для первоначального получения файлов. Для каждого шага проверить код возврата.

```powershell
$lab = Join-Path $env:LOCALAPPDATA 'GlagolDev/dictation-translation-t1'
$docs = 'docs/workstreams/dictation-translation'
py -3.12 -m venv "$lab/venv"
$python = "$lab/venv/Scripts/python.exe"
& $python -m pip install -r "$docs/T1-requirements.txt"
& $python "$docs/T1-prepare.py" $lab
& $python "$docs/T1-smoke.py" "$lab/model-int8"
```

[T1-prepare.py](T1-prepare.py) сверяет каждый исходный файл с закреплённым хэшем, конвертирует во временную папку, добавляет notices и проверяет готовые файлы перед переименованием. Уже подготовленный каталог можно проверить повторно. Для отдельной smoke-среды достаточно пакетов ctranslate2, sentencepiece, numpy, PyYAML и psutil в версиях из [списка лабораторных зависимостей](T1-requirements.txt). После подготовки можно отключить сеть тестовой среды и повторить последнюю команду. Сам скрипт сеть для перевода не использует. В изолированном AppContainer добавить `--require-network-denied`, чтобы проверить отказ ОС. [Скрипт проверки](T1-smoke.py)

На исходной машине сохранена также изолированная лабораторная среда для повторения именно указанного замера:

```powershell
& "$lab/container.exe" "$lab\offline" 'T1-smoke.py model-int8 --require-network-denied --report results/smoke.json'
if ($LASTEXITCODE -ne 0) { throw "AppContainer smoke exited with $LASTEXITCODE" }
Get-Content "$lab/offline/results/smoke.json"
```

Для самостоятельной конвертации рецепт использует `ct2-transformers-converter --model <source> --output_dir <output> --quantization int8 --copy_files source.spm target.spm`, `OMP_NUM_THREADS=1`, `PYTHONHASHSEED=0`, `HF_HUB_OFFLINE=1`. Две конвертации на указанном ПК дали одинаковые байты всех пяти файлов модели. [Руководство CTranslate2](https://opennmt.net/CTranslate2/guides/transformers.html) · [Оригинальная модель и авторы](https://huggingface.co/Helsinki-NLP/opus-mt-tc-big-zle-en/tree/09a40f722d6d8b76aaad6fe51a06c914622a13d1)

## Контракт для нативного worker в T2

1. Закодировать финальную русскую строку с помощью `source.spm` в **строковые pieces**. Добавить ровно один `</s>` в конец входа. Переключатель языка и префикс целевого языка для этого checkpoint не нужны. CTranslate2 сопоставляет pieces с `shared_vocabulary.json`. Числовые ID отдельных SentencePiece-моделей нельзя напрямую подставлять вместо ID общего словаря.
2. Передать в Translator на CPU. В сохранённом CT2 config `add_source_bos=false`, `add_source_eos=false`, `decoder_start_token="</s>"`, `unk_token="<unk>"`. Старт декодера задаёт сама модель. В исходном HF config старт — pad ID 61016, EOS — 25565. Конвертер Marian использует нулевой стартовый embedding и удаляет завершающий pad из словаря.
3. Повторить параметры прогона: beam 4, ограничение входа 512 токенов с EOS, выхода 512. В HF tokenizer `model_max_length=512` при 1024 позициях в конфигурации архитектуры. В T2 делить длинный вход заранее с бюджетом 511 pieces + EOS на фрагмент. Если исчерпан выходной лимит, обработать как возможное усечение перед доставкой.
4. Взять первую гипотезу, декодировать **через target.spm** в UTF-8. Только готовая строка передаётся следующему этапу. Пример вызовов и границы таймеров приведены в [T1-smoke.py](T1-smoke.py).
5. Первый вариант импорта — копирование проверенного `payload` в каталог компонентов через staging с повторной проверкой хэшей. Для T2 собрать отдельный нативный x64 worker с CTranslate2 и SentencePiece, сохранить его собственный бинарный манифест. Прототип T1 использует Python-обвязку для вызова нативного движка.

## Лицензии и состав среды

- Веса опубликованы по CC BY 4.0. Файлы `NOTICE.txt` и `CC-BY-4.0.txt` входят в проверяемый комплект модели. Первый указывает авторов, источник и преобразование весов в CT2 INT8. [Текст атрибуции](T1-NOTICE.txt) · [Лицензия](https://creativecommons.org/licenses/by/4.0/)
- CTranslate2 4.9.1 — MIT, SentencePiece 0.2.3 — Apache-2.0. Тексты upstream-лицензий сохранены в локальной папке `notices`. При поставке собственного worker приложить их и notices включённых сторонних библиотек. [CTranslate2 LICENSE](https://github.com/OpenNMT/CTranslate2/blob/v4.9.1/LICENSE) · [SentencePiece LICENSE](https://github.com/google/sentencepiece/blob/v0.2.3/LICENSE)
- В разделе `lab_runtime_files` манифеста перечислены нативные DLL/PYD двух проверенных Windows wheels. SHA-256 архивов CPython 3.12 x64: CTranslate2 — `627aeb62a3a5a27266f9ebae820189c12eea8db713c8c202ea331c9ec47effcf`, SentencePiece — `972af959c63cde446210a8935524806820c253afa4b0a97d83c206b857085f44`. Оба скачаны и сверены с PyPI. Файл ctranslate2.dll идентифицирован хэшем из wheel версии 4.9.1. [CTranslate2 на PyPI](https://pypi.org/project/ctranslate2/4.9.1/#files) · [SentencePiece на PyPI](https://pypi.org/project/sentencepiece/0.2.3/#files)
- `dumpbin /dependents` показал зависимость ctranslate2.dll от Intel `libiomp5md.dll` (FileVersion 20250910) и системного VC/UCRT. В wheel также есть NVIDIA `cudnn64_9.dll` 9.10.2.21, которую Python-обвязка загружает при импорте. SentencePiece wheel содержит MSVCP 14.40.33810.0 и VCOMP 14.51.36231.0. У этих бинарников отдельные условия распространения. В T2 выбрать CPU-only сборку, зафиксировать фактические DLL, происхождение и notices именно этой сборки. Для VC Runtime учитывать список Microsoft REDIST, для бинарников Intel — условия конкретного дистрибутива, при включении cuDNN — требования NVIDIA. Лабораторные wheels остаются инструментом воспроизведения. [Microsoft VC++](https://learn.microsoft.com/cpp/windows/redistributing-visual-cpp-files) · [Intel oneMKL](https://www.intel.com/content/www/us/en/developer/articles/tool/onemkl-license-faq.html) · [NVIDIA cuDNN](https://docs.nvidia.com/deeplearning/cudnn/backend/latest/reference/eula.html)
