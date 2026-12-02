# Журнал перевода диктовки

## 2026-11-29 — передача плана

Codex подготовил серию от свежего origin/main на ветке `codex/dictation-translation-plan`. База Git: `{"scope":"main","sha":"6641b7e9b9885a31ae8e8c0d70eab0d1d87cdab2"}`. План первой версии охватывает локальную русскую диктовку и английский текст на выходе. Рабочая точка подключения сверена по session.rs и pipeline.rs. Лингвистическую оценку проводит пользователь вручную. Модель, worker и приложение в рамках планирования не запускались. NEXT — T1, исполнитель свободен.

Проверки плана из корня репозитория на Windows x64, Node v24.19.0, pnpm 12.4.1. `pnpm runbook:test` — код 0, 53 passed, 0 failed. `pnpm context:refresh` — код 0, context-status write: OK. `pnpm runbook:check` — код 0, runbook-check OK (31 series). Эти результаты относятся к документам и учёту задач.

## 2026-11-29T12:12:26.931Z — T1 взят в работу

База плана {"scope":"local","sha":"1618bac"}, база main {"scope":"main","sha":"6641b7e"}. План пока в локальной ветке. Цель — комплект INT8 и офлайн-запуск на Windows.

## 2026-11-29T12:22:34.917Z — T1 завершён

Windows 11 x64 26300, Ryzen 7 7730U. Команды, версии, размеры и границы измерений — в [отчёте](T1-windows.md). Конвертер завершился с кодом 0. AppContainer без сетевых capabilities: контрольный TCP получил 10013, две выдачи непустого UTF-8, код 0. Отдельный T1-prepare.py с чистого каталога и T1-smoke.py — код 0, хэши совпали. Повреждённый CC-BY-4.0.txt — ожидаемый код 1, Artifact mismatch. pnpm runbook:test — код 0, 53 passed, 0 failed. Оценка перевода глазами принадлежит пользователю. Проверка на старом процессоре — NOT_RUN. NEXT T2, claim снят.
Итоговый контекст из корня репозитория: pnpm context:refresh — код 0, context-status write: OK. pnpm runbook:check — код 0, runbook-check OK (31 series).

## 2026-11-29T12:24:22.082Z — T2 взят в работу

База T1 {"scope":"local","sha":"8e17a6e"}. T1 ещё в локальной ветке. Подключаю импорт комплекта и нативный процесс перевода.

## 2026-11-29T12:30:24.967Z — T2: реализация и сборка

Импорт проверяет комплект T1 и сверяет SHA-256 отдельного EXE с хэшем, заданным при сборке Глагола. Промежуточный каталог заменяет активный только после проверки. Нативный процесс использует CTranslate2/Ruy и SentencePiece. Запущены сборка MSVC/Ninja и проверки Rust. Первоначальная конфигурация CMake 4.2.0 вернула код 1 на минимальной версии cpu_features. Повтор с CMAKE_POLICY_VERSION_MINIMUM=3.5 дошёл до компиляции. Далее — проверить полный жизненный цикл на реальном комплекте.

## 2026-11-29T12:35:02.545Z — T2: восстановление сборки

Ninja/MSVC остановился на RC1212 в ресурсе protobuf: флаги C++ SentencePiece дошли до rc.exe. Для автономного поддерева SentencePiece у RC отдельная команда. Для генерации используется upstream protoc 36.2, архив проверен по GitHub SHA-256. Clippy прошёл с кодом 0. Тесты ранбука: 53 passed, 0 failed.

## 2026-11-29T12:40:26.140Z — T2 завершён

Windows 11 x64 26300, Ryzen 7 7730U. cmake --build <native-build> --target glagol-translation-worker -j 8 — код 0, Linking CXX executable. Первоначальная сборка остановилась на RC1212, второй технический отказ C1083 устранила явная зависимость от absl::status. Финальный EXE: 2690560 байт, SHA-256 8ca7126b80113935db908f2949f45e5f24ed50b448f1d4b2cb5a8c8109412340. dumpbin: три системные DLL, Dependent Load Flag 0800.

container.exe <offline> t2-check.py — код 0, WSAEACCES 10013, два коротких вызова и вход на 624 токена, parent_exit_verified=true. Прогон не оценивает смысл формулировок. Первый запуск теста Rust начал работу до перелинковки EXE и во время повторного импорта получил ожидаемый отказ Integrity (код 101). Финальный прогон использовал отдельную копию EXE с закреплённым хэшем — код 0, 1 passed, T2 PASS: staging recovery, warm reuse, worker restart, integrity, repair, removal.

Из корня: cargo fmt --manifest-path src-tauri/Cargo.toml --check — код 0; cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings — код 0, Finished dev profile; cargo test --locked --manifest-path src-tauri/Cargo.toml — код 0, 465 passed, 8 ignored. pnpm runbook:test — код 0, 53 passed. Пользовательские сценарии через хоткей относятся к T3/T4. NEXT T3, claim снят.
Итоговые проверки из корня: pnpm context:refresh — код 0, context-status write: OK. pnpm runbook:check — код 0, runbook-check OK (31 series).

## 2026-11-29T17:12:26.046Z — T3 взят в работу

База T2 {"scope":"local","sha":"bf7df9e"}. T2 ещё в локальной ветке. Работаю с общей сессией диктовки, учётом распознавания и статусом перевода.

## 2026-11-29T17:16:56.871Z — T3: общая сессия диктовки

Сессия читает dictation_translate_to_english вместе с активным профилем. Опция действует при явно выбранном русском языке в локальном режиме. Оба хоткея продолжают вызывать общий on_pressed и run_session. После очистки текста сессия ждёт перевод с общим пределом 60 секунд и передаёт готовую строку существующей вставке. Ошибка перевода учитывает длительность распознанной речи, история по согласию хранит только доставленный текст или сообщение об ошибке. В индикаторе есть состояние translating на RU/EN. Запущены гейты Rust, сборка frontend и тесты ранбука.

## 2026-11-29T17:19:23.351Z — T3 завершён

Windows 11 x64 26300, Rust 1.98.1 MSVC, Node v24.19.0, pnpm 12.4.1. Из корня: `cargo test --locked --manifest-path src-tauri/Cargo.toml --lib dictation:: -- --quiet` — код 0, 178 passed, 0 failed, 1 ignored. Подмены проверили очистку до перевода, вставку ровно один раз, буфер при отказе авто-вставки и сохранность буфера при пустом ответе, сбое и задержке. Проверки SQLite подтвердили учёт распознавания после сбоя и opt-in историю без исходного текста. Оба хоткея сходятся в on_pressed и run_session, проверено по коду. Физические хоткеи и оценка перевода — NOT_RUN.

`cargo fmt --manifest-path src-tauri/Cargo.toml --check`, `cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`, `cargo test --locked --manifest-path src-tauri/Cargo.toml --quiet` — коды 0, 471 passed, 8 ignored в полном прогоне. `pnpm exec tsc --noEmit` и `pnpm build` — коды 0, I18N PASS: 534 keys, Vite built. `pnpm runbook:test` — код 0, 53 passed, 0 failed. NEXT T4, claim снят.
Итоговые проверки из корня: pnpm context:refresh — код 0, context-status write: OK. pnpm runbook:check — код 0, runbook-check OK (31 series).

## 2026-11-29T17:21:34.468Z — T4 взят в работу

База T3 {"scope":"local","sha":"f88ac7e"}. T3 ещё в локальной ветке. Разрабатываю настройку, импорт комплекта и справку.

## 2026-11-29T17:29:43.090Z — T4: настройки и справка

Выбран локальный импорт одной папки с семью файлами модели и закреплённым EXE. Файлы суммарно 248720357 байт сверены со списком T1 и SHA-256 T2. Rust-команды используют системный выбор папки, канал прогресса и отмену. Удаление сначала выключает сохранённую опцию. Настройка, справка, README и пользовательские руководства доступны на RU/EN. Production frontend проверен в Chromium с подменой IPC, оба языка прошли Help → Show, прогресс, отмену, повторное открытие, выключение и удаление. Полный Rust-прогон прошёл, отдельный нативный прогон прогресса и отмены ещё идёт.

## 2026-11-29T17:30:49.624Z — T4 завершён

Windows 11 x64 26300, Rust 1.98.1 MSVC, Node v24.19.0 и pnpm 12.4.1. Из корня: cargo fmt --manifest-path src-tauri/Cargo.toml --check и cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings — код 0, Finished dev profile. cargo test --locked --manifest-path src-tauri/Cargo.toml --quiet — код 0, 472 passed, 0 failed, 8 ignored. Отдельно GLAGOL_TRANSLATION_WORKER_SHA256 закреплён по комплекту, cargo test --locked --manifest-path src-tauri/Cargo.toml --lib native_translation_component -- --ignored --nocapture — код 0, 1 passed. Тест включает отмену после начала копирования, отказ от замены при неверном EXE и ход импорта. Тест SQLite проверил отсутствие старой настройки, сохранение на диске при повторном открытии и сброс при удалении.

pnpm exec tsc --noEmit и pnpm build — код 0, I18N PASS: 556 keys, Vite built. Из корня pnpm exec vite preview на 127.0.0.1:14326, node <temp>/check-dictation-translation.cjs — код 0. Обе локали: PASS: Help → Show, import progress, cancel, reopen, disable, remove. Chromium использовал production frontend и подмену Tauri IPC, без системного диалога. pnpm runbook:test — код 0, 53 passed. Реальная установка и оценка перевода — NOT_RUN. NEXT T5, claim снят.
Итоговые проверки из корня: pnpm context:refresh — код 0, context-status write: OK. pnpm runbook:check — код 0, runbook-check OK (31 series).

## 2026-11-29T17:35:41.514Z — T5 взят в работу

База T4 {"scope":"local","sha":"2ff8141"}. Сборка локального пилота с отдельно проверенным комплектом перевода.

## 2026-11-29T17:42:59.576Z — T5 завершён

Собран локальный кандидат {"scope":"local","sha":"c2de495037d1b2328fcdb60130ea6d3aa1cdb460"}. pnpm tauri build --config src-tauri/tauri.translation-pilot.conf.json — код 0, Finished 1 bundle. Windows 11 x64 26300, Ryzen 7 7730U, Rust 1.98.1 MSVC, Node 24.19.0, pnpm 12.4.1. 7-Zip 26.05 l -ba -slt и x — код 0, Type = Nsis и Everything is Ok. Установщик 10845385 байт, SHA-256 547b3c4de08d6c84bb37424bda25f478a07951be9e9ced055927ceb47018d0c6. Индекс NSIS свободен от файлов моделей и движков речи и перевода. Точная идентификация и пути — [инструкция T5](T5-pilot.md).

Из корня: cargo fmt --manifest-path src-tauri/Cargo.toml --check и cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings — код 0. С закреплённым EXE cargo test --locked --manifest-path src-tauri/Cargo.toml --quiet — код 0, 472 passed, 8 ignored. cargo test --locked --manifest-path src-tauri/Cargo.toml --lib native_translation_component -- --ignored --nocapture — код 0, 1 passed на реальном комплекте. pnpm exec tsc --noEmit, node scripts/i18n-check.mjs и pnpm build внутри Tauri — коды 0, I18N PASS: 556 keys, Vite built. pnpm runbook:test — код 0, 53 passed.

Manual: из NSIS извлечены EXE и pdfium.dll, запущено отдельное окно Glagol Translation Pilot, в его каталоге появился собственный glagol.db, журнал сообщает UI ready. В отдельный профиль скопированы только GigaAM v4 и сопутствующие файлы, четыре хэша сверены с каталогом. Пользователь остановил управление окном и взял проверку на себя. Реальные хоткеи, смена фокуса, системный диалог импорта, установка NSIS и качество фраз — NOT_RUN. Собранный пилот и инструкция готовы, claim снят, серия завершена.
Итоговые проверки из корня: pnpm context:refresh — код 0, context-status write: OK. pnpm runbook:check — код 0, runbook-check OK (31 series).

## 2026-11-29T18:02:55.469Z — ручная оценка после передачи пилота

Manual. Пользователь прислал английские результаты четырёх проб. Сверка Codex с русскими заданиями дала 7/10, 6/10 и 6/10 для частей задания на сайт и 8/10 для делового письма. В инструкции T5 сохранены данные о модели и категории ошибок. Только английские результаты были доступны для сверки, причину ошибок по стадиям установить нельзя. Исходная речь и английские тексты в evidence не сохранены. Пробы не подтверждают покрытие обоих хоткеев или проверку установки NSIS.

Проверки документации из корня на Windows 11 Home x64 26300, Node 24.19.0, pnpm 12.4.1. pnpm context:refresh — код 0, context-status write: OK. pnpm runbook:check — код 0, runbook-check OK (31 series). pnpm runbook:test — код 0, 53 passed, 0 failed.

## 2026-11-29T18:10:42.651Z — T6, начало Hy-MT3

Claim Codex, ветка codex/dictation-translation-t6. База {"scope":"local","sha":"14a20ccfcc0a48ce26ef258912bcfaa9bd3e9031"}. После fetch origin/main остаётся предком, но работа T1–T5 доступна только в локальной ветке T5, поэтому T6 начат от неё. Ручные оценки в рабочем дереве сохранены. Модель Tencent готовится отдельно с прямым переводом RU → EN. Модель OPUS-MT и её каталог сохраняются. Миграция SQLite не нужна, выбор хранится в app_settings.

## 2026-11-29T18:22:11.825Z — T6, рабочий процесс и интеграция

Tencent GGUF Q4 и лицензии закреплены по размеру и SHA-256 в T6-artifacts.json. Native CMake 4.2.0, Ninja 1.13.0, MSVC 19.44, Windows 11 x64 26300, Ryzen 7 7730U. Команда сборки из T6-windows.md завершилась с кодом 0, Linking CXX executable glagol-hy-mt3-worker.exe. EXE 5139456 байт, SHA-256 cc0860f0d1885b46ff602823ab2be80df88eac0b70ee8c9acdcd594d8f65695d. dumpbin: KERNEL32.dll, ADVAPI32.dll, Dependent Load Flag 0800. Локальный AppContainer без сетевых capabilities, container.exe <offline> <t6-check.py> — код 0, TCP 10013, два непустых ответа UTF-8 за 1590,4 и 3087,6 мс, старт за 1797,3 мс, выход при завершении родителя подтверждён. Без AppContainer два прямых IPC-запроса заняли 979 и 1698 мс. Время не включает STT, импорт и проверку файлов менеджером.

Выбор сохраняется в app_settings без миграции. OPUS-MT сохраняет исходную версию каталога и хэш работника, Hy-MT3 использует отдельный каталог. Диктовка фиксирует модель при начале записи. Cargo fmt --check, clippy --all-targets -- -D warnings и cargo test --quiet из Windows-окружения прошли с кодом 0, 472 passed, 0 failed, 9 ignored. pnpm exec tsc --noEmit, node scripts/i18n-check.mjs и pnpm build — код 0, I18N PASS: 558 keys, Vite built. Отдельные Rust-проверки на реальных комплектах и сборка NSIS ещё идут.

<a id="t6-final-checks"></a>

## 2026-11-29T18:26:19.451Z — T6, локальный пилот готов

Окружение Windows 11 Home x64 26300, Ryzen 7 7730U, Rust 1.98.1 MSVC, Node 24.19.0, pnpm 12.4.1, Tauri CLI 2.11.1. Все проверки из корня. С закреплёнными EXE обе команды cargo test --locked --manifest-path src-tauri/Cargo.toml --lib <фильтр> -- --ignored --nocapture дали код 0. native_translation_component: T2 PASS, 1 passed. native_hy_mt3_keeps_opus_mt: T6 PASS, 1 passed. Оба комплекта одновременно готовы, Hy-MT3 повторно используется, OPUS-MT работает после удаления Hy-MT3 в изолированном профиле. Пересборка исходника CTranslate2-работника с общим протоколом — код 0, Linking CXX executable. Сборка приложения сохраняет предыдущий pin и файл OPUS-MT.

pnpm tauri build --config src-tauri/tauri.translation-pilot.conf.json — код 0, Finished 1 bundle. 7-Zip 26.05 l -ba -slt и x — код 0, Type = Nsis, Everything is Ok. Файлы переводчиков в архив не входят. [Пути, размеры и хэши](T6-windows.md#локальная-сборка-для-ручной-пробы).

Manual. Запущенный из T6 portable EXE показал обе карточки в «Настройки → Диктовка». Ранее импортированный OPUS-MT отмечен как выбранный. SHA-256 установленного EXE OPUS-MT совпадает с T5. В карточке Hy-MT3 отображается «Импортировать и включить», комплект готов в import-package. Первичный опрос журнального маркера старта завершился по таймауту, окно и IPC настроек подтверждены интерактивно. Системная установка NSIS, фактическая речь, хоткеи и качество перевода — NOT_RUN. Выход T6 является локальным, claim снят.

pnpm runbook:test — код 0, 53 passed, 0 failed.

pnpm context:refresh — код 0, context-status write: OK. pnpm runbook:check — код 0, runbook-check OK (31 series). git diff --check — код 0.

## 2026-11-29T18:49:19.308Z — ручные пробы и выбор для релиза

Manual. Пользователь провёл четыре пробы в двух вариантах пилота. Средние оценки Codex — OPUS-MT 6,75/10 и Hy-MT3 8,5/10. [Оценки и восстановленные русские эталоны](T6-manual-evaluation.md). Решение пользователя — оставить Hy-MT3 для релиза и убрать OPUS-MT вместе с её файлами. NEXT T7, pending, без claim. В этом проходе обновлена документация. Код, модельные файлы, настройки установки и релиз не менялись.

pnpm context:refresh — код 0, context-status write: OK. pnpm runbook:check — код 0, runbook-check OK (31 series). git diff --check — код 0. Сборка и тесты приложения не запускались.

## 2026-11-29T18:51:26.182Z — T7, удаление OPUS-MT

Claim Codex. База {"scope":"local","sha":"14a20ccfcc0a48ce26ef258912bcfaa9bd3e9031"} и незакоммиченная реализация T6 в рабочем дереве. Работа T6 ещё не в main. Удаление OPUS-MT из приложения и его локальных файлов согласовано. Миграция схемы SQLite не нужна.

<a id="t7-complete"></a>

## 2026-11-30T08:31:43.383Z — T7, локальный пилот с Hy-MT3

Из приложения удалены выбор OPUS-MT, её нативный worker и пин сборки. На старте новая сборка очищает только каталоги установленного и начатого импорта OPUS-MT. Устаревшее значение выбора убирается из app_settings. Если Hy-MT3 установлена, включённый перевод сохраняется. Если комплекта нет, перевод выключается до импорта.

Локально удалены старый установленный комплект в профиле пилота, скачанные и конвертированные веса T1, импортный комплект T4 и EXE OPUS-MT в T1 и T2. Последующая адресная проверка показала отсутствие старого комплекта, model.bin и glagol-translation-worker.exe в известных местах. Размер Hy-MT3 соответствует манифесту. Get-FileHash -Algorithm SHA256 для установленного GGUF совпал с закреплённым хэшем bae6e591103654ff43ef0de7d1492f6e6df1f955505f6bb2cc52e86fc399a942. Автоматическая проверка заблокировала рекурсивную очистку остатка кэша сборки CTranslate2. Главный EXE работника удалён адресно. В кэше остались материалы зависимостей.

Windows 11 Home x64 26300, Ryzen 7 7730U, Rust 1.98.1 MSVC, Node 24.19.0, pnpm 12.4.1, Tauri CLI 2.11.1. Из корня cargo fmt --manifest-path src-tauri/Cargo.toml --check и cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings — код 0. cargo test --locked --manifest-path src-tauri/Cargo.toml --quiet — код 0, 473 passed, 0 failed, 8 ignored. В том числе проверен переход со старого профиля.

pnpm tauri build --config src-tauri/tauri.translation-pilot.conf.json с пином Hy-MT3 — код 0, Finished 1 bundle. Встроенная сборка интерфейса прошла tsc, i18n и Vite. 7-Zip 26.05 l -ba -slt и x — код 0, Type = Nsis, Everything is Ok. [Запуск, размеры и SHA-256](T7-windows.md). Ручная диктовка и публичная доставка — NOT_RUN. Выход локальный, claim снят.

pnpm context:refresh — код 0, context-status write: OK. pnpm runbook:check — код 0, runbook-check OK (31 series). git diff --check — код 0.

<a id="t7-user-manual"></a>

## 2026-11-30T08:41:13.194Z — пользователь подтвердил ручную проверку

Manual, reported. Пользователь сообщил, что ручная проверка локального пилота T7 прошла успешно. Перечень отдельных сценариев не указан. Запись подтверждает оценку пользователя. Публичная доставка не выполнялась.

## 2026-12-02T18:48:16.303Z — T8, штатное скачивание Hy-MT3

Claim Codex, ветка codex/dictation-translation-t8 от origin/main {"scope":"main","sha":"fa2f05b62828fb12ccdfac3591d14423801232b8"}. Версия 0.9.1. Переиспользуем загрузчик моделей и опубликованный ZIP с фиксированным SHA-256. Ручной импорт сохраняется для установки из заранее полученной папки.

<a id="t8-complete"></a>

## 2026-12-02T18:58:07.362Z — T8, локальная сборка 0.9.1

Hy-MT3 скачивается из настроек по закреплённому URL релиза v0.9.0. Общий загрузчик сохраняет .part и проверяет размер и SHA-256 ZIP. Установщик распаковывает только ожидаемые файлы в промежуточную папку и проверяет их хэши перед активацией. Доступны отмена, продолжение и ручной импорт. Каталог готовой модели и настройка перевода сохранены. Обновлены встроенная справка, README, оба руководства и CHANGELOG.

Из корня Windows 11 Home x64, Rust 1.98.1 MSVC, Node 24.19.0, pnpm 12.4.1. cargo fmt --manifest-path src-tauri/Cargo.toml --check и cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings — код 0. cargo test --locked --manifest-path src-tauri/Cargo.toml --quiet — код 0, 473 passed, 9 ignored. pnpm exec tsc --noEmit, node scripts/i18n-check.mjs, pnpm build — код 0, I18N PASS: 552 keys, Vite built. pnpm runbook:test — код 0, 53 passed.

cargo test --locked --manifest-path src-tauri/Cargo.toml --lib native_translation_download_resumes_and_installs -- --ignored --nocapture — код 0, 1 passed. Первые байты взяты из локального релизного ZIP, последние 65 536 байт скачаны с GitHub по Range. Проверены отмена, сохранение частичной загрузки, SHA-256 ZIP и комплекта, установка и удаление в отдельном пустом профиле. Полное повторное скачивание и ручная проверка диктовки не выполнялись.

pnpm tauri build — код 0, Finished 1 bundle. 7z l -ba -slt с локальным 7-Zip — код 0. EXE ProductVersion 0.9.1, комплекта Hy-MT3 в NSIS нет. Get-FileHash -Algorithm SHA256 — код 0. src-tauri/target/release/bundle/nsis/Glagol_0.9.1_x64-setup.exe, 10861847 байт, SHA-256 b31b2433deb334e8b9386db888b75b1bd49b2a926da9798b89a88ef14edf4259. Подпись обновителя, установка на рабочий компьютер и публикация не выполнялись.

T8 завершён. Остальные активные серии сохранены. Сборка готова к ручной проверке пользователем.

<a id="t8-user-manual"></a>

## 2026-12-02T19:42:32.113Z — ручная проверка T8 и решение по импорту

Manual, reported. Пользователь подтвердил работоспособность 0.9.1 и заметил кнопку импорта. Частные сценарии не уточнялись. По запросу убираем импорт из папки для единого способа установки. Проверка кода подтвердила закреплённые SHA-256 файлов при старом импорте.

T9: claim Codex, ветка codex/dictation-translation-t9, база origin/main {"scope":"main","sha":"fa2f05b62828fb12ccdfac3591d14423801232b8"}. T8 ещё находится в локальных изменениях, они перенесены в текущую ветку без коммита.

<a id="t9-complete"></a>

## 2026-12-02T19:59:13.829Z — T9, повторная сборка 0.9.1 без выбора папки

В настройках, IPC и установщике компонента остался путь скачивания закреплённого ZIP. Удалены выбор папки и операция импорта. Уже установленная модель 0.9.0/0.9.1 используется из того же каталога. Обновлены RU/EN тексты и руководства.

Из корня Windows 11 Home x64, Rust 1.98.1 MSVC, Node 24.19.0, pnpm 12.4.1. cargo fmt --manifest-path src-tauri/Cargo.toml --check, cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings и cargo test --locked --manifest-path src-tauri/Cargo.toml --quiet — код 0, 473 passed, 9 ignored. cargo test --locked --manifest-path src-tauri/Cargo.toml --lib translation::tests::native_translation_ -- --ignored --nocapture — код 0, 2 passed. Проверены продолжение загрузки с GitHub, отмена, отказ при изменённом двигателе, восстановление, повторный запуск и удаление. Тесты использовали опубликованный ZIP и отдельный профиль.

pnpm exec tsc --noEmit и pnpm tauri build — код 0, I18N PASS: 551 keys, Finished 1 bundle. Сборка интерфейса содержит download_translation, строки и IPC импорта отсутствуют. 7z l -ba -slt и Get-FileHash — код 0, EXE ProductVersion 0.9.1, модели в NSIS нет. src-tauri/target/release/bundle/nsis/Glagol_0.9.1_x64-setup.exe, 10864076 байт, SHA-256 cce7f5153defe4ca4ef893e94e8f566744a444402eec36c3857790e7e9a16aba. Это новая локальная сборка по тому же пути. Ручной прогон данной сборки, подпись и публикация не выполнялись.

pnpm runbook:test — код 0, 53 passed. T9 завершён, остальные активные серии сохранены.
