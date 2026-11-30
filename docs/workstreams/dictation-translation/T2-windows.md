# T2. Установка компонента и процесс перевода

Глагол регистрирует отдельный менеджер `translation::Translation` на старте. Для тестового запуска передать ему отдельный каталог приложения. При импорте менеджер создаёт подкаталог `dictation_translation` в app-local data. Файлы распознавания, озвучки и базы лежат отдельно.

## Сборка процесса на Windows x64

Из корня репозитория в PowerShell. Нужны MSVC Build Tools с x64 SDK, Git, CMake и Ninja. Для каждой команды проверить код возврата. CMake 4.2.0 и Ninja 1.13.0 можно получить в отдельной среде Python только для сборки.

```powershell
$lab = Join-Path $env:LOCALAPPDATA 'GlagolDev/dictation-translation-t2'
New-Item -ItemType Directory -Force $lab | Out-Null
py -3.12 -m venv "$lab/buildenv"
& "$lab/buildenv/Scripts/python.exe" -m pip install cmake==4.2.0 ninja==1.13.0
git clone --filter=blob:none --branch v4.9.1 --depth 1 --recurse-submodules --shallow-submodules https://github.com/OpenNMT/CTranslate2.git "$lab/CTranslate2"
git clone --filter=blob:none --branch v0.2.3 --depth 1 https://github.com/google/sentencepiece.git "$lab/sentencepiece"
git -C "$lab/CTranslate2" rev-parse HEAD
git -C "$lab/sentencepiece" rev-parse HEAD
git -C "$lab/CTranslate2" submodule status --recursive

$protoc = "$lab/protoc-36.2-win64.zip"
curl.exe -fsSL 'https://github.com/protocolbuffers/protobuf/releases/download/v36.2/protoc-36.2-win64.zip' -o $protoc
if ($LASTEXITCODE -ne 0) { throw 'protoc download failed' }
if ((Get-FileHash -LiteralPath $protoc).Hash -ne 'F0C128DC0D8492ECEECE83BB459A4C0E316764B929FFBF1AA416357FD644EDD3') { throw 'protoc hash mismatch' }
Expand-Archive -LiteralPath $protoc -DestinationPath "$lab/protoc-36.2"

$env:Path = "$lab/buildenv/Scripts;$env:Path"
$vs = 'C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools'
$command = 'call "'+$vs+'\VC\Auxiliary\Build\vcvars64.bat" >nul && cmake -S src-tauri/native/translation -B "'+$lab+'/native-build" -G Ninja -DCMAKE_POLICY_VERSION_MINIMUM=3.5 -DCMAKE_BUILD_TYPE=Release -DCT2_SOURCE="'+$lab+'/CTranslate2" -DSPM_SOURCE="'+$lab+'/sentencepiece" -DSPM_PROTOC_EXECUTABLE="'+$lab+'/protoc-36.2/bin/protoc.exe"'
cmd.exe /d /c $command
$command = 'call "'+$vs+'\VC\Auxiliary\Build\vcvars64.bat" >nul && cmake --build "'+$lab+'/native-build" --target glagol-translation-worker -j 8'
cmd.exe /d /c $command
```

Сверить ревизии CTranslate2 `88e735ac42a2a97c7c10daec4e7ce9db49edf562` и SentencePiece `eafd99cf3b8bfa5101c2c5f42aab2cc39947938d`. CPU-библиотеки CTranslate2 и SentencePiece статически связаны с EXE. Параметры сборки выбирают Ruy и выключают Intel MKL и OpenMP. При конфигурации SentencePiece CMake получает его закреплённые зависимости по тегам. Среда Python T1 нужна для воспроизведения комплекта модели.

Локальный проверенный EXE занимает **2 690 560 байт**, SHA-256 `8ca7126b80113935db908f2949f45e5f24ed50b448f1d4b2cb5a8c8109412340`. Доступен в `%LOCALAPPDATA%\GlagolDev\dictation-translation-t2\verified\glagol-translation-worker.exe`. `dumpbin /dependents` показал только KERNEL32.dll, bcrypt.dll и dbghelp.dll. `/loadconfig` подтвердил флаг `0800` для загрузки этих DLL из системного каталога.

Для notices сохранить лицензии привязанных исходников CTranslate2, SentencePiece, Ruy, cpu_features, cpuinfo, spdlog, Abseil, protobuf/utf8_range, а также лицензии использованных встроенных заголовков и статической сборки MSVC. В проверенном дереве Ruy — `363f252289fb7a1fba1703d99196524698cb884d`, Abseil — `2065f4ded0558c6f89fee67c8e5228feb4eb960e`, protobuf — `2c74169b34066ceb8ddb6b882fcb3fb32d737a55`. Атрибуция модели уже в комплекте T1.

## Подключение к локальной сборке

```powershell
$t1 = Join-Path $env:LOCALAPPDATA 'GlagolDev/dictation-translation-t1'
$env:GLAGOL_T1_MODEL = "$t1/model-int8"
New-Item -ItemType Directory -Force "$lab/verified" | Out-Null
Copy-Item "$lab/native-build/glagol-translation-worker.exe" "$lab/verified"
$env:GLAGOL_T2_WORKER = "$lab/verified/glagol-translation-worker.exe"
$env:GLAGOL_TRANSLATION_WORKER_SHA256 = (Get-FileHash -LiteralPath $env:GLAGOL_T2_WORKER -Algorithm SHA256).Hash
cargo test --locked --manifest-path src-tauri/Cargo.toml --lib native_translation_component -- --ignored --nocapture
```

`GLAGOL_TRANSLATION_WORKER_SHA256` читается компилятором из доверенного локального артефакта. Пользовательский импорт проходит проверку против уже закреплённого хэша. При обычной сборке без этого значения состояние менеджера — `Unavailable`. Для локальной сборки пилотного приложения использовать тот же хэш. Для будущей поставки потребуется закрепить артефакт и подготовить notices статически связанных библиотек.

Менеджер принимает каталог из T1 и путь к EXE. Он копирует только перечисленные в [манифесте](T1-artifacts.json) имена, сверяет размер и SHA-256 в ходе записи, затем активирует каталог через переименование. Временная незавершённая папка очищается при повторе, удалении и после отмены. Состояние `Repair` означает, что прежние файлы не проходят проверку. Операции импорта, удаления и перевода сериализованы. T2 проверяется из Rust на отдельном профиле, подключение к диктовке идёт в T3, настройка и UI импорта — в T4.

## IPC и поведение

- Старт из проверенного каталога модели с PID родителя. Нативный процесс ждёт завершения родителя по Windows process handle. stdin/stdout в бинарном режиме, stderr перенаправлен. Работа с файлами начинается после проверки хэшей родителем.
- Один запрос состоит из длины uint32 little-endian и до 32 КиБ UTF-8. Нулевая длина закрывает процесс. Ответ состоит из байта статуса и длины в том же формате, с пределом 256 КиБ. На старте пустой успешный ответ означает готовность. Ошибка содержит только статус.
- Worker предпочитает границу предложения, затем границу слова, для входа длиннее 511 токенов. Каждый фрагмент получает EOS. Результаты соединяются по порядку. Для каждого фрагмента требуется непустой результат и EOS в пределах 512 выходных токенов.
- Предел ожидания старта процесса 15 секунд, ответа 30 секунд. Вызовы переиспользуют процесс после успеха. Ошибка, таймаут и отмена ожидающего Rust-вызова приводят к завершению процесса. Следующий перевод запускает его заново.

## Офлайн-прогон

Windows 11 x64 26300, Ryzen 7 7730U, CTranslate2/Ruy INT8, один экземпляр с четырьмя потоками. Нативный процесс запущен из Windows AppContainer без сетевых capabilities. Контрольный TCP-вызов вернул 10013 (WSAEACCES). Старт до готовности — 404,5 мс. Два перевода короткой синтетической строки в одном процессе — 303,3 и 269,2 мс. Вход длиной 624 токена обработан за 5216,4 мс. Все ответы непустые, UTF-8. После завершения отслеживаемого процесса родителя worker завершился. Замеры IPC изолированного запуска охватывают инициализацию и перевод без времени на проверку файлов менеджером. Качество оценивает пользователь, совместимость со старым ПК требует отдельного прогона.
