# T7. Windows-пилот с Hy-MT3

В настройках локального перевода русской диктовки осталась Tencent Hy-MT3
1.8B Q4. При первом запуске после T6 Глагол удаляет устаревший выбор
переводчика из настроек, очищает каталоги OPUS-MT в профиле и подхватывает
установленный комплект Hy-MT3. Если Hy-MT3 ещё предстоит импортировать,
приложение выключает перевод. Вручную OPUS-MT удалять из профиля не требуется.

## Запуск для ручной проверки

1. Запустите `%LOCALAPPDATA%\GlagolDev\dictation-translation-t7\portable\glagol-translation-pilot.exe`
   с папкой `resources` рядом. Профиль тот же, что у T6. Если открыт
   прежний пилот, завершите его через «Выход» в трее.
2. В **Настройки → Диктовка → Переводить диктовку на английский** доступна
   Hy-MT3. Если она уже установлена, её комплект подхватится автоматически.
   Если нужен импорт, выберите папку
   `%LOCALAPPDATA%\GlagolDev\dictation-translation-t6\import-package`.

## Идентификация локальной сборки

Из корня репозитория выполнено
`pnpm tauri build --config src-tauri/tauri.translation-pilot.conf.json`
с `GLAGOL_HY_MT3_WORKER_SHA256=cc0860f0d1885b46ff602823ab2be80df88eac0b70ee8c9acdcd594d8f65695d`.
При подготовке релизной сборки задать SHA-256 проверенного движка Hy-MT3.
Комплект модели и движка поставляется отдельно.

[Манифест Hy-MT3](T6-artifacts.json) · [Сборка движка](T6-windows.md#воспроизвести-комплект-windows-x64)

| Файл | Размер, байт | SHA-256 |
|---|---:|---|
| `Glagol Translation Pilot_0.8.0_x64-setup.exe` | 10 862 242 | `bafc787d7b6e20acfa5f3bbd01e2c814ff6bbebb5dd6e5c877132f48fb4c7e07` |
| `portable/glagol-translation-pilot.exe` | 32 493 056 | `e3a1a0215ba25477de4e5e8635a15b78ea491057e4ef93a1d818ef40008587e4` |
