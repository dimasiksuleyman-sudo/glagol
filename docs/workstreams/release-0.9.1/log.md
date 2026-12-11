# Журнал выпуска 0.9.1

<a id="r1-start"></a>

## 2026-12-02T20:20:20.220Z — подготовка релиза

Пользователь сообщил «Работает, можно делать релиз». Manual, reported для финальной сборки T9. Отдельные сценарии и чистая установка не уточнены. Claim Codex, ветка codex/release-0.9.1-r1 от origin/main {"scope":"main","sha":"fa2f05b62828fb12ccdfac3591d14423801232b8"}. Рабочие изменения T8/T9 отсутствуют вне локальной ветки.

Get-FileHash -Algorithm SHA256 и Get-Item — код 0. Сборка T9: Glagol_0.9.1_x64-setup.exe, 10864076 байт, SHA-256 cce7f5153defe4ca4ef893e94e8f566744a444402eec36c3857790e7e9a16aba. Копия для подписи в %LOCALAPPDATA%/GlagolDev/release-0.9.1. Открыт локальный PowerShell для ввода пароля сопровождающим. Архив берётся из v0.9.0.

<a id="r2-signed-draft"></a>

## 2026-12-02T20:24:26.015Z — PR №67 и подписанный черновик

[PR №67](https://github.com/dimasiksuleyman-sudo/glagol/pull/67) содержит корневой README и заметки 0.9.1. Исходники {"scope":"local","sha":"f85078f246b1cd16b1b66e01c1e9a996af14631e"}. Windows CI 46962443578 выполняется. Для слияния запрошено подтверждение.

Локальный pnpm tauri signer sign — код 0. node scripts/release-assets.mjs --dir <release-dir> --notes-file docs/releases/v0.9.1.notes.txt и verify.exe — код 0. Подпись проверена ключом из v0.9.0 для обеих записей Windows. gh release create --draft и verify-release-091.ps1 -Draft — код 0. GitHub подтвердил SHA-256 и размеры установщика, latest.json и SHA256SUMS.txt. Для публикации требуется успешный CI и привязка тега к main после слияния.

<a id="r1-ci"></a>

## 2026-12-02T20:29:42.686Z — CI PR №67 прошёл

Из корня репозитория gh run watch 46962443578 --exit-status — код 0, Quality gates (Windows) success. Готовы подписанный черновик, исходники и корневой README. Ожидается явное согласие на слияние PR №67 в main. После слияния сверить дерево с f85078f, поменять целевой коммит черновика и проверить публичные файлы после публикации.

<a id="r1-merged"></a>

## 2026-12-02T20:32:21.783Z — PR №67 слит, черновик на main

Пользователь явно разрешил слияние и публикацию. GitHub подтвердил слияние [PR №67](https://github.com/dimasiksuleyman-sudo/glagol/pull/67) в {"scope":"main","sha":"da7a50a3ad0c744c36d3c01dc4949515a1ba91f3"}. Git fetch origin main и git diff --exit-code f85078f da7a50a3ad0c744c36d3c01dc4949515a1ba91f3 — код 0, деревья совпадают. Verify-release-091.ps1 -Draft после переноса цели — код 0, SHA-256 и размеры трёх файлов совпали. Зелёный CI PR 46962443578 относится к этому дереву. CI push 46964323677 начат. Claim Codex, ветка codex/release-0.9.1-r2.

<a id="r2-published"></a>

## 2026-12-02T20:33:18.028Z — опубликован Glagol 0.9.1

[GitHub Release](https://github.com/dimasiksuleyman-sudo/glagol/releases/tag/v0.9.1) опубликован 2026-12-02T20:32:36Z как latest. Тег {"scope":"release","sha":"da7a50a3ad0c744c36d3c01dc4949515a1ba91f3","ref":"refs/tags/v0.9.1"} указывает на merge PR №67. README в origin/main описывает установку Hy-MT3 из настроек.

Из корня, Windows 11 Home x64, PowerShell 7. gh release edit v0.9.1 --draft=false --latest=true — код 0. verify-release-091.ps1 (%LOCALAPPDATA%/GlagolDev/release-0.9.1) — код 0. curl.exe скачал три публичных файла, Get-FileHash подтвердил размеры и SHA-256, latest.json получен по адресу автообновления. git ls-remote и git fetch origin tag v0.9.1 подтвердили SHA тега.

- PASS Glagol_0.9.1_x64-setup.exe (10864076 bytes), SHA-256 cce7f5153defe4ca4ef893e94e8f566744a444402eec36c3857790e7e9a16aba
- PASS latest.json (1871 bytes), SHA-256 44210f26d3b8abed7fe373f14ea6c5a93fcfac28c5d932fc34bbda10de4db300
- PASS SHA256SUMS.txt (93 bytes), SHA-256 5493e7a77d68bdba1635929f860482631f1d104ddd173664b1007f12d6e46a60
- PASS existing Hy-MT3 URL, HTTP 206 1

Комплект модели остаётся в релизе 0.9.0. Его публичная ссылка вернула HTTP 206 на запрос одного байта. Проверка получения и установки обновления через интерфейс и отдельная чистая установка NSIS — NOT_RUN. Пользователь подтвердил работоспособность той же локальной сборки T9.

R2 и серия закрыты. Остальные активные серии сохранены.
