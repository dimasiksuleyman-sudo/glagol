# G1. Кандидаты и запуск GigaAM v4 на Windows

Сверка на 28 ноября 2026 года. Для следующего шага выбран **v4 E2E RNN-T Q8_0 на отдельном Windows CLI**. Официальные веса CTC дадут сравнение по качеству после запуска в эталонном рантайме. База Глагола для G2 — **v3 E2E CTC Q8_0**, контроль — v3 E2E RNN-T Q8_0. Продуктовый каталог находится в [catalog.rs](../../../src-tauri/src/stt/local/catalog.rs).

## Артефакты и лицензии

В таблице байты и SHA-256 основных файлов. Для Safetensors хеши взяты из данных LFS издателя. Для остальных файлов снимок целиком закреплён ревизией, включая конфиг, код модели, токенизаторы и VAD там, где они есть.

| Кандидат | Зафиксированный источник | Файл, байты | SHA-256 |
|---|---|---|---|
| v3 E2E CTC, GGUF Q8_0 | [handy-computer, 075dff8](https://huggingface.co/handy-computer/gigaam-v3-e2e-ctc-gguf/tree/075dff81f843cf23d22b4ce943ffdc4dd8650cd7) | `gigaam-v3-e2e-ctc-Q8_0.gguf`, 272151136 | `9ccce4750dc813a493d96ca15ee251712bedec15ac9a02fa3d2bd732f08ae5eb` |
| v3 E2E RNN-T, GGUF Q8_0 | [handy-computer, f719d70](https://huggingface.co/handy-computer/gigaam-v3-e2e-rnnt-gguf/tree/f719d70812344f4d0fb8c11c0887b190501a7465) | `gigaam-v3-e2e-rnnt-Q8_0.gguf`, 273724832 | `78d63b47723b7f8d78c6113a6ef983b5a86e2a86f6c273e1f5cb6967b1c4467a` |
| v4 CTC, E2E и raw, исходные веса | [ai-sage, 5b81216](https://huggingface.co/ai-sage/GigaAM-v4/tree/5b81216afa29c8b5a1a3e64c424c8416e18c1e5b) | `model.safetensors`, 472290154 | `f82cd5d3ef5158ac0318a21c207129da04040a191ca1c49078192826e3c01eed` |
| v4 RNN-T, E2E и raw, исходные веса | [ai-sage, 9fe3ebf](https://huggingface.co/ai-sage/GigaAM-v4/tree/9fe3ebf50c9e0cce5eed60d546938632238b6a96) | `model.safetensors`, 486276070 | `2c38690c38edbd9dfc2190f1a2dacdcfbea2a692078457fc145a6034c031840a` |
| v4 E2E RNN-T, GGUF Q8_0 | [70sh1, 2a312d7](https://huggingface.co/70sh1/gigaam-v4-e2e-rnnt-gguf/tree/2a312d783963ca3433768281faea00cdcf2569c5) | `gigaam-v4-e2e-rnnt-Q8_0.gguf`, 255076352 | `debd6179b9948beba5c60c0944285e577f732610dd50dee1233884e4b46e3e29` |
| Multilingual v2 RNN-T, E2E и raw, исходные веса | [ai-sage, c21483b](https://huggingface.co/ai-sage/GigaAM-Multilingual-v2/tree/c21483b5e185ff32f6fb2e2c801f92f4e7fbfee8) | `model.safetensors`, 1574765402 | `1ea6b24faa308791b02e6916450a63b2a2ff401a7d890e08deaf34fc2acfe869` |

Веса в таблице заявлены под MIT. При распространении GGUF приложить исходную лицензию модели и сохранить атрибуцию конверсии. Для сборки движка сохранить `LICENSE`, `THIRD-PARTY-LICENSES.md` и `ggml/LICENSE` из закреплённых исходников. [MIT GigaAM-v4](https://huggingface.co/ai-sage/GigaAM-v4/blob/5b81216afa29c8b5a1a3e64c424c8416e18c1e5b/LICENSE) · [MIT Multilingual v2](https://huggingface.co/ai-sage/GigaAM-Multilingual-v2/blob/c21483b5e185ff32f6fb2e2c801f92f4e7fbfee8/LICENSE) · [Лицензии порта](https://github.com/70sh1/transcribe.cpp/blob/4d860cd81b0b4cf89973d14e6a42d8891ca47f81/THIRD-PARTY-LICENSES.md)

## Совместимость

| Путь | CPU на Windows x64 | Vulkan на Windows x64 |
|---|---|---|
| v3 CTC и RNN-T, transcribe.cpp 0.2.3 | Текущая сборка Глагола, исторические замеры | Текущая сборка Глагола, исторические замеры |
| v4 E2E RNN-T, форк 70sh1, `4d860cd81b0b4cf89973d14e6a42d8891ca47f81` | CLI собран и запущен на Ryzen 7 7730U, CPU | Конфигурация прервана из-за отсутствия Vulkan SDK |
| v4 CTC и RNN-T, официальный Safetensors | CTC E2E запущена через Transformers/PyTorch на CPU. Для RNN-T подготовлен путь с тем же интерфейсом, прогон предстоит в G2 | В этом пути Vulkan отсутствует |
| v4 CTC, нативный GGUF | Порт 70sh1 покрывает только RNN-T. Для нативного сравнения требуются конвертер CTC и проверка вывода | То же условие, затем сборка с Vulkan SDK |
| Multilingual v2 | Код для конверсии обсуждается в №279, есть отдельный порт в wavo. Запуск в transcribe.cpp предстоит проверить | Поддержка в целевой Windows-сборке Глагола предстоит проверить |

У текущего [transcribe.cpp v0.5.1](https://github.com/handy-computer/transcribe.cpp/releases/tag/v0.5.1) и его основной ветки при сверке одна ревизия `4a4e08f99c62ae1036551c259477fe4f3127f092`. Windows CPU/Vulkan-архив доступен, но GigaAM в исходниках использует Conformer v3. Поддержка Zapformer обсуждается в открытом №279. Windows-архив форка не опубликован. Multilingual v2 требует учёта языка в энкодере. Официальный интерфейс принимает `language="auto"` при загрузке и позволяет задать `language="ru"` при распознавании. [Исходники v0.5.1](https://github.com/handy-computer/transcribe.cpp/blob/v0.5.1/src/arch/gigaam/encoder.cpp) · [Обсуждение поддержки](https://github.com/handy-computer/transcribe.cpp/issues/279) · [Порт wavo](https://github.com/vladkens/wavo/pull/120) · [Карточка Multilingual v2](https://huggingface.co/ai-sage/GigaAM-Multilingual-v2)

Архив v3 `transcribe-native-0.2.3-windows-x86_64-cpu-vulkan.tar.gz` — 20077848 байт, SHA-256 `dac5b6038aaf8777cab541b0f854a79e34f13e5892266229f64c61d34a879e49`. Для контроля v3 на новом движке архив 0.5.1 с тем же суффиксом — 17824610 байт, SHA-256 `166c38a7f65bed1ee2d6e7b688e7e99da3092469e185ecb1edd618231164bf86`. Размеры и хеши опубликованы в GitHub Releases. [Архив v0.2.3](https://github.com/handy-computer/transcribe.cpp/releases/tag/v0.2.3) · [Архив v0.5.1](https://github.com/handy-computer/transcribe.cpp/releases/tag/v0.5.1)

### Почему нужен отдельный CLI

В [engine.rs](../../../src-tauri/src/stt/local/engine.rs) строго сверяется версия 0.2.3 и используются Rust-структуры под её ABI. `dumpbin /exports` показал все 17 символов `transcribe_*`, к которым обращается Глагол. При попытке загрузить обе DLL в один процесс вторая загрузка вернула WinError 127. В отдельных процессах обе DLL загрузились. В структуру `transcribe_model_load_params` добавлено поле `no_mmap`. В двух отдельных процессах `transcribe_abi_struct_size` вернула 24 байта у 0.2.3 и 32 у порта. Функция инициализации обнуляет весь размер структуры своей версии. Подмена DLL способна записать за пределами буфера Rust. Для возможного G4 проверить все использованные символы, размеры структур, перечисления и обработку статусов по тому же заголовку. Для G1/G2 CLI и его DLL запускаются из отдельной папки. [Заголовок 0.2.3](https://github.com/handy-computer/transcribe.cpp/blob/v0.2.3/include/transcribe.h) · [Заголовок порта](https://github.com/70sh1/transcribe.cpp/blob/4d860cd81b0b4cf89973d14e6a42d8891ca47f81/include/transcribe.h)

## Воспроизведение CPU на Windows

Нужны MSVC Build Tools 2022 с Windows SDK, Git и CMake. Указать короткий абсолютный путь к новому каталогу, доступному на запись. Команды выполняются по порядку в PowerShell, после каждой native-команды проверить код возврата.

```powershell
$d = Join-Path $env:TEMP 'glagol-gigaam-v4-g1'
New-Item -ItemType Directory -Force $d | Out-Null
git clone --single-branch --branch gigaam-v4 https://github.com/70sh1/transcribe.cpp.git "$d/src"
git -C "$d/src" checkout --detach 4d860cd81b0b4cf89973d14e6a42d8891ca47f81
cmake -S "$d/src" -B "$d/build-cpu" -G 'Visual Studio 17 2022' -A x64 -DTRANSCRIBE_BUILD_TESTS=OFF -DTRANSCRIBE_BUILD_SHARED=ON -DTRANSCRIBE_X86_CONSERVATIVE=ON -DTRANSCRIBE_VULKAN=OFF
cmake --build "$d/build-cpu" --config Release --target transcribe-cli --parallel 4
$weight = 'gigaam-v4-e2e-rnnt-Q8_0.gguf'
curl.exe -fL "https://huggingface.co/70sh1/gigaam-v4-e2e-rnnt-gguf/resolve/2a312d783963ca3433768281faea00cdcf2569c5/$weight" -o "$d/$weight"
if ((Get-Item "$d/$weight").Length -ne 255076352 -or
    (Get-FileHash "$d/$weight").Hash -ne 'debd6179b9948beba5c60c0944285e577f732610dd50dee1233884e4b46e3e29') {
    throw 'Unexpected GigaAM v4 GGUF'
}
curl.exe -fL https://cdn.chatwm.opensmodel.sberdevices.ru/GigaAM/example.wav -o "$d/example.wav"
& "$d/build-cpu/bin/Release/transcribe-cli.exe" -m "$d/$weight" --backend cpu --threads 4 -o "$d/v4-rnnt-cpu.txt" "$d/example.wav"
```

`TRANSCRIBE_X86_CONSERVATIVE=ON` отключает целевые оптимизации AVX2 и другие расширения, если их явно не включили. Это проверка запуска. Для замера скорости в G3 записать профиль сборки и сравнить его с используемой сборкой v3. Запуск на реальном ПК без AVX2 пока предстоит проверить. Для Vulkan создать отдельный `build-vulkan` с `-DTRANSCRIBE_VULKAN=ON` и установленным SDK. В CLI запросить `--backend vulkan` и проверить фактический backend. [Инструкция Windows для порта](https://github.com/70sh1/transcribe.cpp/blob/4d860cd81b0b4cf89973d14e6a42d8891ca47f81/docs/build-windows.md)

SHA-256 публичного `example.wav` в проверке G1 — `d8aaaa18a5098d7c6de0595ae7ac1e64cacd0d4022af3595213bdaf23be77e69`.

## Эталон CTC на CPU

Использовать Python 3.12 x64 в отдельном venv. Скачивать файлы по закреплённой ревизии и загружать модель из локального снимка. `trust_remote_code=True` исполняет Python-код модели из этого снимка. Команды предназначены для испытаний в отдельном окружении.

```powershell
python -m venv "$d/ref"
$p = "$d/ref/Scripts/python.exe"
& $p -m pip install --index-url https://download.pytorch.org/whl/cpu torch==2.9.1 torchaudio==2.9.1
& $p -m pip install transformers==4.57.6 hydra-core==1.3.2 sentencepiece==0.2.1 soundfile==0.13.1 numpy==2.4.6
$dest = Join-Path $d 'official-ctc'
New-Item -ItemType Directory -Force $dest | Out-Null
$base = 'https://huggingface.co/ai-sage/GigaAM-v4/resolve/5b81216afa29c8b5a1a3e64c424c8416e18c1e5b'
foreach ($name in @('config.json','modeling_gigaam.py','LICENSE','model.safetensors','vad_config.json','vad.safetensors')) {
    curl.exe -fsSL "$base/$name" -o "$dest/$name"
    if ($LASTEXITCODE -ne 0) { throw "Download failed: $name" }
}
if ((Get-FileHash "$dest/model.safetensors").Hash -ne 'f82cd5d3ef5158ac0318a21c207129da04040a191ca1c49078192826e3c01eed' -or
    (Get-FileHash "$dest/vad.safetensors").Hash -ne 'fd8dfeba717992416d7f76689977c4ae9e9cc99737c1853ed625355b9f2bf692') {
    throw 'Unexpected CTC weights'
}
@'
from pathlib import Path
import sys

from transformers import AutoModel

snapshot = Path(sys.argv[1])
audio = Path(sys.argv[2])
model = AutoModel.from_pretrained(
    str(snapshot), trust_remote_code=True, local_files_only=True,
    device="cpu", fp16_encoder=False,
).eval()
text = model.transcribe(str(audio))["e2e"].text.strip()
if not text:
    raise RuntimeError("Empty E2E output")
print("Official CTC E2E UTF-8 bytes:", len(text.encode("utf-8")))
'@ | Set-Content -Encoding utf8 "$d/run-ctc.py"
& $p "$d/run-ctc.py" $dest "$d/example.wav"
```

Для эталона RNN-T использовать отдельный снимок `9fe3ebf50c9e0cce5eed60d546938632238b6a96`, добавить `e2e_tokenizer.model` и `raw_tokenizer.model` и сверить хеш основного файла по таблице. Для сравнения нативной RNN-T в G2 сохранять форматированный вывод обеих реализаций на открытых или специально созданных записях. [Официальный интерфейс GigaAM-v4](https://huggingface.co/ai-sage/GigaAM-v4)

Для продолжения на этом ПК сборка, исходники, проверенные веса, WAV и venv находятся в `%TEMP%\glagol-gigaam-v4-g1`. Если каталог очищен, его можно восстановить командами выше. В G2 сначала повторить действующую v3 на фиксированных записях, затем сверить в том числе нативную v4 RNN-T с официальной RNN-T. Два успешных запуска G1 показывают доступность кандидатов для испытаний. Качество распознавания оценит G2, задержку — G3.
