# Журнал Glagol 0.9.0

## 2026-11-30T08:57:04.914Z — R1, подготовка начата

Claim Codex, ветка codex/release-0.9.0-r1. База {"scope":"local","sha":"14a20ccfcc0a48ce26ef258912bcfaa9bd3e9031"} и рабочие изменения S3/T7, которых ещё нет в main. После fetch origin/main {"scope":"main","sha":"6641b7e9b9885a31ae8e8c0d70eab0d1d87cdab2"} — предок HEAD. gh release view показал v0.8.0 как последний выпуск с установщиком, latest.json и SHA256SUMS. Пользователь подтвердил ручную проверку T7 и запуск работ по выпуску. Пароль подписи вводится пользователем в локальном терминале.

Пин Hy-MT3 переносится из параметра пилотной сборки в релизный исходник. Миграция SQLite не нужна.

## 2026-11-30T09:00:41.866Z — версия 0.9.0 и комплект Hy-MT3

Версия синхронизирована в package.json, Cargo.toml, Cargo.lock и tauri.conf.json. node scripts/check-version.mjs — код 0, Glagol 0.9.0. Windows x64 с AVX2 использует закреплённый SHA-256 работника из исходника. README и обе USER_GUIDE указывают на отдельный ZIP, заметки для страницы релиза и обновителя готовы.

7-Zip 26.05 a -tzip -mx=0, t, l -ba -slt — код 0, Everything is Ok. В архиве четыре файла, исходные SHA-256 совпали с пинами, размер ZIP 1353583016 байт, SHA-256 6b2240bbaa1bc8699d0680973db43314a0ecdfe9c157b9637eff9583b11840a1. Локальная папка %LOCALAPPDATA%/GlagolDev/release-0.9.0. node --test scripts/release-assets.test.mjs — код 0, 4 passed. Сборка основного NSIS выполняется локально.
