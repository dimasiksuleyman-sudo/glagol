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
