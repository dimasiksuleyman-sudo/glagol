# Журнал Glagol 0.9.0

## 2026-11-30T08:57:04.914Z — R1, подготовка начата

Claim Codex, ветка codex/release-0.9.0-r1. База {"scope":"local","sha":"14a20ccfcc0a48ce26ef258912bcfaa9bd3e9031"} и рабочие изменения S3/T7, которых ещё нет в main. После fetch origin/main {"scope":"main","sha":"6641b7e9b9885a31ae8e8c0d70eab0d1d87cdab2"} — предок HEAD. gh release view показал v0.8.0 как последний выпуск с установщиком, latest.json и SHA256SUMS. Пользователь подтвердил ручную проверку T7 и запуск работ по выпуску. Пароль подписи вводится пользователем в локальном терминале.

Пин Hy-MT3 переносится из параметра пилотной сборки в релизный исходник. Миграция SQLite не нужна.

## 2026-11-30T09:00:41.866Z — версия 0.9.0 и комплект Hy-MT3

Версия синхронизирована в package.json, Cargo.toml, Cargo.lock и tauri.conf.json. node scripts/check-version.mjs — код 0, Glagol 0.9.0. Windows x64 с AVX2 использует закреплённый SHA-256 работника из исходника. README и обе USER_GUIDE указывают на отдельный ZIP, заметки для страницы релиза и обновителя готовы.

7-Zip 26.05 a -tzip -mx=0, t, l -ba -slt — код 0, Everything is Ok. В архиве четыре файла, исходные SHA-256 совпали с пинами, размер ZIP 1353583016 байт, SHA-256 6b2240bbaa1bc8699d0680973db43314a0ecdfe9c157b9637eff9583b11840a1. Локальная папка %LOCALAPPDATA%/GlagolDev/release-0.9.0. node --test scripts/release-assets.test.mjs — код 0, 4 passed. Сборка основного NSIS выполняется локально.

<a id="r1-local-artifacts"></a>

## 2026-11-30T09:06:19.075Z — локальные файлы и PR №66

Из корня pnpm tauri build — код 0, Finished 1 bundle. Исходник {"scope":"local","sha":"3756ea8ae5a932abce91c8b7d8994bb0f838ff8c"}. Установщик Glagol_0.9.0_x64-setup.exe 10863706 байт, SHA-256 16c0d3250517b4463ad1c2e4bf0496ec4d94e24437339d4cc116937d71eba030. 7-Zip 26.05 l -ba -slt и x — код 0, Everything is Ok. Извлечены glagol.exe (ProductVersion 0.9.0) и pdfium.dll. Веса и worker отсутствуют в NSIS. ZIP модели 1353583016 байт, SHA-256 6b2240bbaa1bc8699d0680973db43314a0ecdfe9c157b9637eff9583b11840a1.

Из корня Windows: node scripts/check-version.mjs и cargo fmt --check — код 0. cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings — код 0, Finished. cargo test --locked --manifest-path src-tauri/Cargo.toml --quiet — код 0, 473 passed, 8 ignored. pnpm runbook:test — код 0, 53 passed. PR №66 в режиме draft, проверка [Windows CI](https://github.com/dimasiksuleyman-sudo/glagol/actions/runs/46386729455) выполняется. Терминал подписи открыт для локального ввода пароля сопровождающим. Результат подписи пока ожидается.

<a id="r2-local-signature"></a>

## 2026-11-30T09:07:45.257Z — подпись обновления и проба ZIP

Пользователь ввёл пароль в отдельном локальном PowerShell. pnpm tauri signer sign — код 0, появился файл .sig. Проверка verify.exe (minisign-verify) с публичным ключом из tauri.conf.json — код 0, Updater signature verified. node scripts/release-assets.mjs --dir <release-dir> --notes-file docs/releases/v0.9.0.notes.txt — код 0. Проверены версия, обе записи Windows и UTF-8 заметки в latest.json. SHA256SUMS.txt содержит хэши NSIS и ZIP Hy-MT3.

Извлечение ZIP посредством 7-Zip — код 0, Everything is Ok. cargo test --release --locked --manifest-path src-tauri/Cargo.toml --lib native_translation_component -- --ignored --nocapture на распакованном релизном комплекте — код 0, 1 passed. Импорт, отмена, запуск и повторное использование worker, восстановление и удаление проверены в отдельном временном профиле. Чистая установка NSIS и самообновление через GitHub ещё не проверены.

<a id="r1-merged"></a>

## 2026-11-30T09:09:22.690Z — R1 завершён, PR №66 в main

[Windows CI](https://github.com/dimasiksuleyman-sudo/glagol/actions/runs/46386729455) для {"scope":"local","sha":"3756ea8ae5a932abce91c8b7d8994bb0f838ff8c"} — completed / success. Пользователь явно разрешил слияние. GitHub подтвердил merge [PR №66](https://github.com/dimasiksuleyman-sudo/glagol/pull/66) в {"scope":"main","sha":"fa2f05b62828fb12ccdfac3591d14423801232b8"}. git diff --exit-code между исходником сборки и результатом слияния — код 0, дерево 64105d8f401b1eeed49f649235944d8217574890 совпадает. Локальная main синхронизирована быстрым перемещением.

R2 ожидает ручной проверки чистой установки и перехода с 0.8.0. Подпись, latest.json, SHA256SUMS и ZIP готовы в %LOCALAPPDATA%/GlagolDev/release-0.9.0. Отдельная среда Windows Sandbox на этом компьютере не найдена. Проверка обновления рабочей установки не выполнялась. Слияние не является публикацией. GitHub Release v0.9.0 отсутствует.

<a id="r2-qa-waiting"></a>

## 2026-11-30T09:13:20.111Z — совместимость ключа обновления, ожидание установки

Из корня: git show v0.8.0:src-tauri/tauri.conf.json, verify.exe и Get-FileHash — код 0. Публичный ключ из тега v0.8.0 проверил подпись 0.9.0 для обеих записей Windows в latest.json. URL и версия совпадают, SHA-256 установщика и ZIP совпали с SHA256SUMS.txt. Это проверка пакета обновления, а результаты установки и обновления ещё ожидаются. На Windows 11 Home не найдены Windows Sandbox, Hyper-V, VirtualBox и VMware. Сопровождающему задан вопрос о результатах ручной проверки. GitHub Release v0.9.0 не опубликован.

<a id="r2-manual-upgrade"></a>

## 2026-11-30T09:15:56.361Z — ручная установка 0.9.0 подтверждена

Manual, reported. Пользователь сам запустил установку и подтвердил, что 0.9.0 работает. До этого в той же папке была зарегистрирована 0.8.0. Get-ItemProperty и Get-Item — код 0, DisplayVersion, ProductVersion и FileVersion равны 0.9.0. Get-FileHash -Algorithm SHA256 — код 0, установленный EXE совпадает с извлечённым из подписанного NSIS. Дополнительную установку агент не запускал. Чистая установка в отдельном Windows-профиле и получение обновления через GitHub остаются NOT_RUN. R2 завершён, следующий шаг R3.

## 2026-11-30T09:17:47.895Z — R3, публикация согласована

Пользователь явно попросил опубликовать 0.9.0. main {"scope":"main","sha":"fa2f05b62828fb12ccdfac3591d14423801232b8"}, Windows CI 46387753436 — success. R2 завершён. Чистая установка остаётся без отдельного прогона. Claim Codex, ветка codex/release-0.9.0-r3.

<a id="r3-published"></a>

## 2026-11-30T10:19:03.749Z — опубликован Glagol 0.9.0

[GitHub Release](https://github.com/dimasiksuleyman-sudo/glagol/releases/tag/v0.9.0) опубликован 2026-11-30T10:18:47Z как latest. Тег {"scope":"release","sha":"fa2f05b62828fb12ccdfac3591d14423801232b8","ref":"refs/tags/v0.9.0"} указывает на merge PR №66 с успешным Windows CI 46387753436.

Из корня репозитория, Windows 11 x64, PowerShell 7. gh release upload — четыре файла в состоянии uploaded. verify-draft-090.ps1 (%LOCALAPPDATA%/GlagolDev/release-0.9.0) — код 0, целевой commit, имена, размеры и SHA-256 прошли сверку. gh release edit v0.9.0 --draft=false --latest=true — код 0.

verify-public-090.ps1 в той же папке — код 0. gh release view подтвердил latest. git ls-remote и git fetch origin tag v0.9.0 подтвердили commit тега. curl.exe и Get-FileHash подтвердили опубликованные установщик, SHA256SUMS.txt и latest.json. Публичный latest.json содержит 0.9.0 и URL подписанного NSIS.

- PASS Glagol_0.9.0_x64-setup.exe (10863706 bytes), SHA-256 16c0d3250517b4463ad1c2e4bf0496ec4d94e24437339d4cc116937d71eba030
- PASS latest.json (1951 bytes), SHA-256 8e25a94a268e6ad2f6e93a89db7142d63b334eeff306c3891dcb4d681543424e
- PASS SHA256SUMS.txt (198 bytes), SHA-256 3d14b57be50c479a5b8d7a74b7703e1f296a0f11a531e8fcde5ba306a438fa7b
- PASS Glagol-Hy-MT3-1.8B-Q4-windows-x64.zip (1353583016 bytes), GitHub SHA-256 6b2240bbaa1bc8699d0680973db43314a0ecdfe9c157b9637eff9583b11840a1, public range 206 1

ZIP целиком повторно не скачивался. SHA-256 архива взят из метаданных GitHub и совпал с локальным пакетом. Публичный URL проверен запросом одного байта. Ручной переход с 0.8.0 подтверждён пользователем. Чистая установка и обновление внутри приложения через GitHub — NOT_RUN.

Серия завершена. Остальные активные серии сохранены.
