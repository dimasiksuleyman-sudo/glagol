# Журнал выпуска 0.9.2

## 2026-12-11T12:51:00.841Z — начало

Пользователь запросил публикацию для проверки автообновления. Свежий origin/main совпадает с тегом v0.9.1. Основа {"scope":"main","sha":"da7a50a3ad0c744c36d3c01dc4949515a1ba91f3"}. Ветка содержит локальные T1 и T2. Записи доставки 0.9.1 перенесены из рабочего дерева предыдущего выпуска. GitHub подтвердил latest v0.9.1.

## 2026-12-11T12:54:29.682Z — установщик и PR

Из корня рабочего дерева, Windows 11 Home x64, pnpm 12.4.1. `pnpm tauri build` с локальным CARGO_TARGET_DIR — код 0, Finished 1 bundle. Версии синхронны, Vite собрал интерфейс, NSIS собрал Glagol_0.9.2_x64-setup.exe (10868912 байт, SHA-256 0038196029991b8dd4c78184c244d20c26ac83a3cdd513a0b9d788b65e9c3a74). `pnpm runbook:check` — код 0, 35 серий. `pnpm release:test` — код 0, 4 теста. Сборка соответствует исходникам PR №68 {"scope":"local","sha":"7de78b347b5588fca24d9312604a9507d2904ba4"}. Запущены CI и локальное окно подписи. Дальше проверить подпись ключом версии 0.9.1 и дождаться CI перед публикацией.

## 2026-12-11T12:55:51.302Z — подписанный черновик

Локальная подпись — код 0. Сверены SHA-256 исходного установщика и путь пакета для двух целей Windows. Из корня рабочего дерева команда prepare-assets.ps1 в каталоге выпуска запустила node scripts/release-assets.mjs и проверку minisign-verify 0.2.5 ключом из v0.9.1. Код 0, PASS updater signature. gh release create v0.9.2 --draft и verify-release.ps1 -Draft — код 0. GitHub принял три файла, хеши и размеры совпадают. Черновик указывает на HEAD PR №68. Публикация после зелёного CI и проверки дерева merge-коммита.

<a id="published"></a>

## 2026-12-11T13:00:30.320Z — опубликована версия 0.9.2

[Release v0.9.2](https://github.com/dimasiksuleyman-sudo/glagol/releases/tag/v0.9.2) опубликован как latest в 2026-12-11T12:59:31Z. [CI PR №68](https://github.com/dimasiksuleyman-sudo/glagol/actions/runs/48786372073) — Quality gates (Windows) pass, 6m52s. PR слит. Тег {"scope":"release","sha":"a8db28bbe0af26b2ffee634ea04f71c333d29b54","ref":"refs/tags/v0.9.2"}. Дерево Git совпало с проверенным HEAD PR (git diff --exit-code, код 0).

Команды из корня рабочего дерева, Windows 11 Home x64. gh run watch 48786372073 --exit-status, gh pr merge 68 --merge --match-head-commit, git fetch origin main, gh release edit v0.9.2 --target (merge SHA), verify-release.ps1 -Draft, gh release edit v0.9.2 --draft=false --latest=true, verify-release.ps1 -Commit (merge SHA), git fetch origin tag v0.9.2 — код 0. После публикации проверены тег, статус latest, подпись через идентичность скачанного и проверенного файла, обе записи Windows и все три публичных файла. latest.json скачан по адресу, который использует установленный Глагол.
- Glagol_0.9.2_x64-setup.exe: 10868912 байт, SHA-256 0038196029991b8dd4c78184c244d20c26ac83a3cdd513a0b9d788b65e9c3a74.
- latest.json: 1799 байт, SHA-256 1a0e47594060b6b0809e6c62d97b29f699681f531437294501304b1176fcdc6e.
- SHA256SUMS.txt: 93 байта, SHA-256 6ffe2f292134a57b83116f7f276eeb4c33cbef7ad15f307c1ab7128c2300e17f.

Проверка установки из 0.9.1 через интерфейс — NOT_RUN, пользователь проверит сам. Серия завершена.

## 2026-12-11T13:22:42.498Z — проверка пользователем

Пользователь сообщил об обновлении. На снимке видно Glagol v0.9.2, экран «Озвучить» и карточку о скорости распознавания. При повторном открытии он видит ту же тему. Повтор исследуется в T3 серии tip-dismissal.
