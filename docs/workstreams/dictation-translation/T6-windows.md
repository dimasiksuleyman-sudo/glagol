# T6. Tencent Hy-MT3 и OPUS-MT в одном профиле

Описание двухмодельной сборки сохранено для истории. Текущая сборка и запуск —
в [инструкции T7](T7-windows.md).

Пилот Windows x64 использует профиль `app.glagol.translation-pilot` от T5.
В настройках перевода рядом с Helsinki-NLP OPUS-MT появляется Tencent Hy-MT3
1.8B. Установленная OPUS-MT сохраняет свой каталог и остаётся выбором старого
профиля. Настройка переводчика применяется в начале следующей диктовки.

## Как попробовать

1. Запустите `%LOCALAPPDATA%\GlagolDev\dictation-translation-t6\portable\glagol-translation-pilot.exe`.
   Оставьте рядом папку `resources`. Если предыдущее окно пилота уже работает,
   выйдите из него через трей перед запуском.
2. В **Настройки → Диктовка** выберите **На этом компьютере** и русский язык.
3. В **Переводить диктовку на английский** нажмите **Импортировать и включить**
   у **Tencent Hy-MT3 1.8B** и выберите
   `%LOCALAPPDATA%\GlagolDev\dictation-translation-t6\import-package`.
   После импорта приложение хранит свою копию комплекта. Для импорта нужно
   около 1,35 ГБ свободного места сверх размера исходной папки.
4. Для возврата к OPUS-MT нажмите **Использовать эту модель** у **Helsinki-NLP
   OPUS-MT**. Если OPUS-MT уже импортирована в T5, повторный импорт не нужен.
   Переключатель перевода возвращает обычную русскую диктовку.

В диагностическом журнале можно сравнить `translation_model`, `translation_ms`
и `release_to_text_ms`. Оба хоткея используют один путь вставки.

## Закреплённые компоненты

Модель — Tencent Hy-MT3 1.8B Q4_K_M, Apache 2.0. Пакет содержит GGUF, лицензию
Tencent, MIT-лицензию llama.cpp и статически собранный EXE. [Ревизии, размеры и
SHA-256](T6-artifacts.json). Рантайм на CPU использует AVX2, четыре потока и
контекст на 4096 токенов. Одна пользовательская реплика использует шаблон Tencent
и инструкцию вывода английского перевода. Декодирование детерминированное.
Лимиты 2048 токенов на вход с инструкцией и 2048 на ответ. Если ответ не
завершился в пределах лимита или таймаута, Глагол показывает ошибку и не
вставляет частичный ответ. Процесс принимает ограниченные запросы через stdio
и завершается при выходе родителя. Движок не открывает сетевой порт.

Установленные комплекты хранятся в двух подкаталогах `dictation_translation`.
Удаление одного освобождает только его файлы. Удаление выбранной модели
выключает перевод. Основной установщик не включает модели и их движки.

## Воспроизвести комплект Windows x64

Нужны MSVC Build Tools 2022 с x64 SDK, CMake 4.2.0 и Ninja 1.13.0.
Подготовка инструментов описана в [сборке T2](T2-windows.md).
Используйте чистый рабочий каталог для следующего прогона и проверяйте коды
возврата команд.

```powershell
$lab = Join-Path $env:LOCALAPPDATA 'GlagolDev/dictation-translation-t6'
$bundle = Join-Path $lab 'import-package'
New-Item -ItemType Directory -Force $bundle | Out-Null
$pins = Get-Content 'docs/workstreams/dictation-translation/T6-artifacts.json' -Raw | ConvertFrom-Json
$source = "https://huggingface.co/$($pins.source_repo)/resolve/$($pins.source_revision)"
foreach ($name in 'Hy-MT3-1.8B-Q4_K_M.gguf', 'LICENSE.txt') {
    curl.exe -fsSL "$source/$name" -o "$bundle/$name"
    if ($LASTEXITCODE -ne 0) { throw "Download failed: $name" }
}
git clone https://github.com/ggml-org/llama.cpp.git "$lab/llama.cpp"
git -C "$lab/llama.cpp" checkout --detach $pins.llama_cpp_revision
if ((git -C "$lab/llama.cpp" rev-parse HEAD) -ne $pins.llama_cpp_revision) {
    throw 'Wrong llama.cpp revision'
}
Copy-Item "$lab/llama.cpp/LICENSE" "$bundle/LICENSE-llama.cpp.txt"
foreach ($artifact in $pins.payload.PSObject.Properties) {
    $file = Get-Item -LiteralPath (Join-Path $bundle $artifact.Name)
    if ($file.Length -ne $artifact.Value.bytes -or
        (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash -ne $artifact.Value.sha256) {
        throw "Invalid artifact: $($artifact.Name)"
    }
}

$env:Path = "$env:LOCALAPPDATA/GlagolDev/dictation-translation-t2/buildenv/Scripts;$env:Path"
$vs = 'C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools'
$command = 'call "'+$vs+'\VC\Auxiliary\Build\vcvars64.bat" >nul && cmake -S src-tauri/native/translation/hy-mt3 -B "'+$lab+'/native-build" -G Ninja -DCMAKE_BUILD_TYPE=Release -DLLAMA_SOURCE="'+$lab+'/llama.cpp" && cmake --build "'+$lab+'/native-build" --target glagol-hy-mt3-worker -j 8'
cmd.exe /d /c $command
if ($LASTEXITCODE -ne 0) { throw 'Worker build failed' }
Copy-Item "$lab/native-build/glagol-hy-mt3-worker.exe" $bundle

# Use the known working OPUS-MT worker from T2/T5 to retain old installations.
$env:GLAGOL_TRANSLATION_WORKER_SHA256 = '8ca7126b80113935db908f2949f45e5f24ed50b448f1d4b2cb5a8c8109412340'
$env:GLAGOL_HY_MT3_WORKER_SHA256 = (Get-FileHash -LiteralPath "$bundle/glagol-hy-mt3-worker.exe" -Algorithm SHA256).Hash
pnpm tauri build --config src-tauri/tauri.translation-pilot.conf.json
```

## Локальная сборка для ручной пробы

Артефакты находятся в `%LOCALAPPDATA%\GlagolDev\dictation-translation-t6`.
В сборку включены пины обоих проверенных работников. Пакет Hy-MT3 занимает
1 353 582 388 байт, включая движок и лицензии.

| Файл | Размер, байт | SHA-256 |
|---|---:|---|
| `glagol-hy-mt3-worker.exe` | 5 139 456 | `cc0860f0d1885b46ff602823ab2be80df88eac0b70ee8c9acdcd594d8f65695d` |
| `Glagol Translation Pilot_0.8.0_x64-setup.exe` | 10 867 771 | `46fde08826400b4ca1076afbfa5ace92e58997d8fc01911929f253d3c9d0c83a` |
| `portable/glagol-translation-pilot.exe` | 32 517 632 | `2e71f9418483db6b7227d1e5be96152521daa63a3e8887d532eec9b8725edbe6` |

В распакованном пилоте открыта настройка перевода. OPUS-MT обнаружена и
выбрана. Комплект Hy-MT3 подготовлен, в карточке доступен импорт. Проверка в
изолированном профиле подтвердила работу обоих комплектов и возврат к OPUS-MT
после удаления Hy-MT3. Проверку качества перевода и физических хоткеев
пользователь выполняет вручную.

[Результаты ручного сравнения и русские эталоны](T6-manual-evaluation.md).
