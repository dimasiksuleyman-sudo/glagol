# Журнал перевода диктовки

## 2026-11-29 — передача плана

Codex подготовил серию от свежего origin/main на ветке `codex/dictation-translation-plan`. База Git: `{"scope":"main","sha":"6641b7e9b9885a31ae8e8c0d70eab0d1d87cdab2"}`. План первой версии охватывает локальную русскую диктовку и английский текст на выходе. Рабочая точка подключения сверена по session.rs и pipeline.rs. Лингвистическую оценку проводит пользователь вручную. Модель, worker и приложение в рамках планирования не запускались. NEXT — T1, исполнитель свободен.

Проверки плана из корня репозитория на Windows x64, Node v24.19.0, pnpm 12.4.1. `pnpm runbook:test` — код 0, 53 passed, 0 failed. `pnpm context:refresh` — код 0, context-status write: OK. `pnpm runbook:check` — код 0, runbook-check OK (31 series). Эти результаты относятся к документам и учёту задач.

## 2026-11-29T12:12:26.931Z — T1 взят в работу

База плана {"scope":"local","sha":"1618bac"}, база main {"scope":"main","sha":"6641b7e"}. План пока в локальной ветке. Цель — комплект INT8 и офлайн-запуск на Windows.

## 2026-11-29T12:22:34.917Z — T1 завершён

Windows 11 x64 26300, Ryzen 7 7730U. Команды, версии, размеры и границы измерений — в [отчёте](T1-windows.md). Конвертер завершился с кодом 0. AppContainer без сетевых capabilities: контрольный TCP получил 10013, две выдачи непустого UTF-8, код 0. Отдельный T1-prepare.py с чистого каталога и T1-smoke.py — код 0, хэши совпали. Повреждённый CC-BY-4.0.txt — ожидаемый код 1, Artifact mismatch. pnpm runbook:test — код 0, 53 passed, 0 failed. Оценка перевода глазами принадлежит пользователю. Проверка на старом процессоре — NOT_RUN. NEXT T2, claim снят.
Итоговый контекст из корня репозитория: pnpm context:refresh — код 0, context-status write: OK. pnpm runbook:check — код 0, runbook-check OK (31 series).
