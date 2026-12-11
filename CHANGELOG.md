# Changelog

All notable changes to Glagol are documented in this file.

The format follows [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/)
and the project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Entries describe **user-visible** behaviour. Internal refactors, test counts,
and dependency version bumps that don't change what the user sees are kept in
the per-session master logs under [`docs/day-logs/`](docs/day-logs/).

## [Unreleased]

## [v0.9.3]

[Release notes / Заметки о выпуске](docs/releases/v0.9.3.md).

### Fixed

- Opening Glagol again, including from the tray, rotates to a different eligible tip. / При повторном запуске и открытии из трея Глагол показывает другую подходящую подсказку.

## [v0.9.2]

[Release notes / Заметки о выпуске](docs/releases/v0.9.2.md).

### Fixed

- «Did you know?» picks a random relevant topic. Dismissed topics stay hidden after updates. / «Знаете ли вы?» случайно выбирает подходящую тему. Закрытые темы больше не появляются, в том числе после обновления.

## [v0.9.1]

[Release notes / Заметки о выпуске](docs/releases/v0.9.1.md).

### Changed

- Install Hy-MT3 from Dictation settings with a resumable download and automatic verification. / Установка Hy-MT3 из настроек диктовки с возобновляемой загрузкой и автоматической проверкой файлов.

## [v0.9.0]

[Release notes / Заметки о выпуске](docs/releases/v0.9.0.md).

### Added

- Optional offline Russian-to-English dictation translation with Tencent Hy-MT3 1.8B in compatible Windows x64 builds. / Локальный перевод русской диктовки на английский с Tencent Hy-MT3 1.8B в совместимых сборках Windows x64.

## [v0.8.0] — 2026-11-28

[Release notes / Заметки о выпуске](docs/releases/v0.8.0.md).

### Added

- Optional CPU pilot for Russian offline dictation with GigaAM v4 CTC ONNX INT8. Choose it in Settings → Dictation. Local timing and delivery logs include the selected model and outcome. / Пилот русской офлайн-диктовки на CPU с GigaAM v4 CTC ONNX INT8. Модель выбирается в «Настройки» → «Диктовка». В журнале местные замеры и исход вставки помечены идентификатором модели.

### Fixed

- The speech preparation screen describes a variable wait. Help shows how to switch dictation models and remove an inactive one. / Экран подготовки озвучки сообщает, что ожидание может занять некоторое время. Справка показывает, как переключать модели диктовки и удалять неактивную модель.
- Both dictation shortcuts insert at the caret in the Glagol editor. If no editable field has focus, the text is copied to the clipboard (GL-016). / Оба хоткея вставляют диктовку в поле Глагола на месте курсора. Если активного поля нет, текст копируется в буфер (GL-016).
- PDF import preserves readable pages and reports failed pages, missing text layers and suspicious font mappings. Password-protected files get a clear message (GL-017). / Импорт PDF сохраняет текст с читаемых страниц и предупреждает о пропущенных страницах, отсутствии текстового слоя и возможной проблеме со шрифтом. Для файлов с паролем показывается понятное сообщение (GL-017).

## [v0.7.0] — 2026-11-21

[Release notes, validation and limits / проверка и ограничения](docs/releases/v0.7.0.md).

### Fixed

- Windows auto-paste waits for shortcut modifiers to clear and sends Ctrl+V as a single batch. If the keys stay down or the window changes, the text is left in the clipboard. This addresses the unwanted KeyTips in new Outlook (GL-013). / Автовставка в Windows ждёт отпускания модификаторов и отправляет Ctrl+V одной последовательностью. Если клавиши остаются нажатыми или окно меняется, текст остаётся в буфере обмена. Это исправление для лишних подсказок клавиш в новом Outlook (GL-013).
- Windows auto-paste uses the window active when dictation starts and skips Windows shell windows. If the intended window is unavailable, the text stays in the clipboard (GL-014). / Автовставка в Windows использует окно, активное в начале диктовки, и пропускает окна оболочки. Если исходное окно недоступно, текст остаётся в буфере обмена (GL-014).
- Choosing local recognition activates a ready model immediately. Pending downloads and remote profile edits show a notice and action beside the mode selector. Drafts survive switching Settings tabs (GL-015). / Выбор локального распознавания сразу активирует готовую модель. Если нужно загрузить модель или сохранить удалённый профиль, рядом с режимом появится плашка с кнопкой. Черновики сохраняются при смене вкладок настроек (GL-015).

### Changed

- Text to speech reads numbers, money, percentages, dates, years, centuries, times, ordinals («2-я», «90-е») and common abbreviations as words, in the grammatical case the Russian context asks for («продал 980 млн акций», «$81,3 млрд», «в 2026 г.»); English text follows English rules. Offline and engine-independent. / Озвучка читает числа, суммы, проценты, даты, годы, века, время, порядковые («2-я», «90-е») и частые сокращения словами — в падеже по русскому контексту («продал 980 млн акций», «$81,3 млрд», «в 2026 г.»); английский текст — по английским правилам. Офлайн и для любого движка.

### Added

- Reading style for Qwen3-TTS on the Synthesize page (even without emotion, calm, news anchor, warm, cheerful or your own description) with a «Listen» check; «Do not read text in brackets» in Settings → Text to speech skips round and square bracket asides in synthesis. / Манера чтения Qwen3-TTS на экране «Озвучить» (ровно без эмоций, спокойно, как диктор новостей, тепло, бодро или своё описание) с проверкой «Послушать»; «Не читать текст в скобках» в «Настройки» → «Озвучка» пропускает при озвучке пояснения в круглых и квадратных скобках.

- Qwen3-TTS speech engine (Settings → Text to speech → Speech engine; Apache 2.0, commercial use allowed): a lively voice with natural intonation for Russian and English, nine named voices, about 1.3 GB downloaded on demand and verified by SHA-256, a hidden worker without network or ports; Glagol picks the graphics card, falls back to a safer mode or the processor when the card runs out of memory and remembers it. Silero stays as the light engine. / Движок озвучки Qwen3-TTS («Настройки» → «Озвучка» → «Движок озвучки»; Apache 2.0, коммерческое использование разрешено): живой голос с естественной интонацией для русского и английского, девять голосов, около 1,3 ГБ скачивается по желанию и проверяется по SHA-256, скрытый процесс без сети и портов; Глагол выбирает видеокарту, при нехватке её памяти переходит в безопасный режим или на процессор и запоминает это. Silero остаётся лёгким вариантом.

- Help adds steps and a Show button for seven topics covering hesitation sounds, Ctrl+Win dictation, hosting and connecting to a local server, the pronunciation dictionary, text preview and AI number reading. / В справке добавлены шаги и кнопка «Показать» для семи тем о звуках-заминках, диктовке по Ctrl+Win, запуске локального сервера и подключении к нему, словаре произношения, предпросмотре текста и чтении чисел через ИИ.

- Saved server and cloud dictation profiles show their last model check and date. Glagol can check the list manually and checks the active remote profile at startup at most once a week. It warns if the model is missing. Catalog checks send no audio and accept responses up to 4 MiB. / У сохранённых серверных и облачных профилей диктовки видны результат и дата проверки модели. Список можно проверить вручную. При запуске Глагол проверяет активный удалённый профиль не чаще раза в неделю и предупреждает, если модели нет. Проверка списка не отправляет аудио и принимает ответы до 4 МиБ.

- Organization server settings can load and filter the model list or accept a manually entered model name. Glagol saves the profile after a successful test with built-in audio. / В настройках «Сервера организации» можно загрузить и отфильтровать список моделей или ввести имя вручную. Глагол сохраняет профиль после успешной проверки на встроенном аудио.

- Optional AI text normalization for document narration (off by default): any OpenAI-compatible service by address and key (RouterAI and AITunnel as quick fill), the model suggested from the service's list, the connection checked before saving, short excerpts with context (at most a tenth of the text; names in Latin letters stay local), local fallback, and a preview on the Synthesize page. / Необязательная ИИ-нормализация для озвучки (выключена по умолчанию): любой OpenAI-совместимый сервис по адресу и ключу (RouterAI и AITunnel — быстрая подстановка), модель предлагается из списка сервиса, подключение проверяется перед сохранением, короткие фрагменты с контекстом (не больше десятой части текста; имена латиницей остаются на компьютере), локальные правила при сбое и предпросмотр на экране «Озвучить».

- Pronunciation dictionary (Settings → Text to speech): «written as → read as» entries with language, whole-word and match-case options, applied before the built-in rules (the longest match wins, single pass); «+» marks stress for Russian voices; check a phrase, listen to it (up to 200 characters), search, switch entries off, CSV import/export; stored in the database and included in backups. / Словарь произношения («Настройки» → «Озвучка»): записи «как написано → как читать» с языком, «целым словом» и учётом регистра, применяются раньше встроенных правил (побеждает самое длинное совпадение, один проход); «+» отмечает ударение для русских голосов; проверка фразы, прослушивание (до 200 символов), поиск, выключение записей, импорт/экспорт CSV; хранится в базе и входит в резервную копию.

- Server for other computers (Settings → Dictation, off by default): this computer serves Russian GigaAM recognition over the local network through an OpenAI-compatible endpoint; office computers connect by pasting a connection code (address + access key) in Organization server → Glagol on another computer. Private networks only, access key always required, requests queue (beyond 32 the server answers «busy» and Glagol clients retry automatically), keep-awake option, firewall help; no speech, text or client addresses are logged. / «Сервер для других компьютеров» («Настройки» → «Диктовка», по умолчанию выключен): компьютер раздаёт русское распознавание GigaAM по локальной сети через OpenAI-совместимый API; офисные компьютеры подключаются вставкой кода подключения (адрес + ключ) в «Сервер организации» → «Глагол на другом компьютере». Только частные сети, ключ обязателен, очередь запросов (сверх 32 сервер отвечает «занят», а клиенты Глагола сами повторяют запрос), «не засыпать», помощь с брандмауэром; речь, текст и адреса компьютеров не пишутся в журнал.

- Also hold Ctrl+Win (Dictation page, off by default, Windows): dictate by holding Ctrl and Win together, as in Wispr Flow, alongside the main shortcut. Another key pressed meanwhile (Ctrl+Win+D) cancels silently; Start does not open after a dictation; elevated windows still need the main shortcut. A keyboard hook tells only Ctrl, Win and "another key" apart and stores nothing. / «Также по удержанию Ctrl+Win» (страница «Диктовка», по умолчанию выключено, Windows): диктовка по удержанию Ctrl и Win вместе, как в Wispr Flow, вместе с основной клавишей. Другая клавиша в это время (Ctrl+Win+D) молча отменяет диктовку; «Пуск» после диктовки не открывается; в окнах от администратора нужна основная клавиша. Хук клавиатуры различает только Ctrl, Win и «другую клавишу» и ничего не сохраняет.

### Changed

- A new installation starts with text to speech off: the first-launch screen shows dictation setup and a note that text to speech can be turned on later in Settings → Text to speech; Silero is not offered or verified until then. Upgrades keep their previous choice. / Новая установка начинает с выключенной озвучкой: на первом запуске — настройка диктовки и подсказка, что озвучку можно включить позже в «Настройки» → «Озвучка»; до этого Silero не предлагается и не проверяется. После обновления прежний выбор сохраняется.

## [v0.6.6] — 2026-11-13

[Release notes, validation and limits / проверка и ограничения](docs/releases/v0.6.6.md).

### Added

- Remove hesitation sounds (Dictation page, on by default): sounds such as "uh", "um", "er", "hmm" and «эм», «э-э», «м-м», «хм» are dropped from the dictated text, with spaces, commas and capitalization repaired; real words like "like" or «ну», «вот» are kept. Works locally for every recognition method. / «Убирать звуки-заминки» (страница «Диктовка», по умолчанию включено): звуки вроде «эм», «э-э», «м-м», «хм» и «uh», «um» убираются из надиктованного текста с исправлением пробелов, запятых и заглавной буквы; настоящие слова вроде «ну», «вот» остаются. Работает локально для любого способа распознавания.

### Fixed

- The dictation indicator check missed a lost indicator over dark windows: it trusted only light backgrounds. It now compares the screen with the colours the indicator can take, so it works on light, dark and black backgrounds, and a lost indicator is rebuilt and shown again during the same dictation instead of after it (once per dictation, GL-006). / Проверка индикатора диктовки не замечала пропажу над тёмными окнами: она доверяла только светлому фону. Теперь она сравнивает экран с цветами, которые может иметь индикатор, поэтому работает на светлом, тёмном и чёрном фоне, а пропавший индикатор пересоздаётся и показывается снова в той же диктовке, а не после неё (один раз за диктовку, GL-006).

## [v0.6.5] — 2026-11-10

[Release notes, validation and limits / проверка и ограничения](docs/releases/v0.6.5.md). Version 0.6.4 was an unpublished test build. / Версия 0.6.4 была неопубликованной тестовой сборкой.

### Added

- Built-in Help with short steps per task and Show, which opens the screen and highlights the real control; an optional «Did you know?» card about unused features (weekly in the first month, then monthly). / Встроенная «Справка» с короткими шагами и кнопкой «Показать», которая открывает экран и подсвечивает нужный элемент; необязательная карточка «Знаете ли вы?» о неиспользованных функциях (раз в неделю в первый месяц, потом раз в месяц).
- Hardware recommendation for Russian local dictation: at startup Glagol detects AVX2 and a discrete graphics card (without loading the model) and recommends GigaAM CTC on the graphics card or on the processor, warning when local recognition will be slow; Apply recommendation sets it up in one click. Recognition speed also shows the waiting time per 10 s of speech for recent dictations. / Рекомендация по железу для русской локальной диктовки: при запуске Глагол определяет AVX2 и дискретную видеокарту (не загружая модель) и рекомендует GigaAM CTC на видеокарте или на процессоре, предупреждая, если локально будет медленно; «Применить рекомендацию» настраивает всё одним нажатием. «Скорость распознавания» также показывает время ожидания на 10 с речи у последних диктовок.

### Changed

- Settings are split into Dictation, Text to speech and General tabs; model management, advanced options and Silero components and license are collapsed. The Dictation page starts with a readiness line and keeps daily controls only; the Library is a compact list with one shared player and search. / Настройки разделены на вкладки «Диктовка», «Озвучка» и «Общие»; управление моделями, дополнительные параметры и компоненты и лицензия Silero свёрнуты. «Диктовка» начинается со строки готовности и содержит только ежедневное; «Библиотека» — компактный список с одним плеером и поиском.
- The dictation indicator has a two-tone outline (light inside, dark outside), so it stays visible on both light and dark backgrounds. / У индикатора диктовки двухцветный контур (светлый внутри, тёмный снаружи), поэтому он виден и на светлом, и на тёмном фоне.

### Fixed

- The dictation indicator could disappear after a long idle period with no display or session event, while every software check reported it as visible. Glagol now rebuilds the hidden indicator after 10 minutes without use and, after each show, checks a few screen pixels within the indicator; if it did not reach the screen, Glagol logs it and rebuilds the window after that dictation (GL-006). / Индикатор диктовки мог пропадать после долгого простоя без событий экрана или сеанса, хотя все программные проверки считали его видимым. Теперь Глагол пересоздаёт скрытый индикатор после 10 минут без использования и после каждого показа проверяет несколько пикселей экрана в пределах индикатора; если он не попал на экран, Глагол пишет это в журнал и пересоздаёт окно после этой диктовки (GL-006).

## [v0.6.3] — 2026-11-09

[Release notes, validation and limits / проверка и ограничения](docs/releases/v0.6.3.md). Version 0.6.2 was an unpublished test build. / Версия 0.6.2 была неопубликованной тестовой сборкой.

### Added

- Settings → Dictation → Recognition speed for the Russian local model: compute on the processor or the graphics card (Vulkan), and choose the number of processor threads. A graphics-card failure falls back to the processor with a warning. One-click hints suggest the graphics card when one was detected and GigaAM CTC (now marked recommended) instead of RNNT. / «Настройки» → «Диктовка» → «Скорость распознавания» для русской локальной модели: считать на процессоре или на видеокарте (Vulkan) и выбрать число потоков процессора. При сбое видеокарты Глагол переходит на процессор и показывает предупреждение. Подсказки в один клик предлагают видеокарту, если она обнаружена, и GigaAM CTC (теперь отмечена как рекомендуемая) вместо RNNT.
- Settings → Local text to speech has a Text to speech switch. When it is off, Glagol does not verify Silero files at startup or preload the model, unloads a warm model, hides the Synthesize page and opens Dictation first; models, acknowledgement and the library are kept. / В «Настройки» → «Локальная озвучка» появился переключатель «Озвучка». Когда он выключен, Глагол не проверяет файлы Silero при запуске и не загружает модель заранее, выгружает уже загруженную модель, скрывает экран «Озвучить» и открывается на «Диктовке»; модели, согласие и библиотека сохраняются.
- Settings → Diagnostics: Detailed log switch and Open log folder. The log now records the processor, the local engine's devices and instruction set, model load and verification time, and the time of each recognition stage, plus how the dictation indicator was shown (monitor, position, whether its page received the state and painted) — never speech, recognized text, documents or keys. / «Настройки» → «Диагностика»: переключатель «Подробный журнал» и кнопка «Открыть папку журналов». В журнал теперь записываются процессор, устройства и набор инструкций локального движка, время проверки и загрузки модели, время каждого этапа распознавания и показ индикатора диктовки (монитор, положение, получила ли страница состояние и отрисовалась ли) — без речи, распознанного текста, документов и ключей.

### Changed

- The hidden dictation indicator window is rebuilt not only after sleep but also after the display turns on, session unlock, remote desktop connect/disconnect, display changes and WebView2 process failures; hiding it after a dictation is decided by the app, so a delayed hide can no longer cancel a new dictation's indicator (GL-006 diagnostics continue). / Скрытое окно индикатора диктовки пересоздаётся не только после сна, но и после включения экрана, разблокировки, подключения/отключения удалённого рабочего стола, смены дисплея и сбоя процесса WebView2; скрытие после диктовки решает программа, поэтому запоздавшее скрытие больше не прячет индикатор новой диктовки (диагностика GL-006 продолжается).
- The first Russian local dictation after start no longer re-hashes the model and runtime every time: a full SHA-256 check is reused for up to 30 days while file sizes and dates are unchanged; repair or a load/recognition error forces the full check. / Первая русская локальная диктовка после запуска больше не пересчитывает хеши модели и движка каждый раз: полная проверка SHA-256 используется до 30 дней, пока размер и дата файлов не меняются; восстановление или ошибка загрузки/распознавания вызывают полную проверку.

## [v0.6.1] — 2026-10-09

[Release notes, validation and limits / проверка и ограничения](docs/releases/v0.6.1.md).

### Added

- The update confirmation shows what is new in the offered version. / Окно подтверждения обновления показывает, что нового в предлагаемой версии.

## [v0.6.0] — 2026-10-09

[Release notes, validation and limits / проверка и ограничения](docs/releases/v0.6.0.md).

### Added

- In-app updates: Settings → Updates shows the current version, checks GitHub for a newer release on request and installs a signed update after confirmation; documents, settings, keys and speech components are kept. An optional automatic check after startup is off by default. / Обновление из программы: «Настройки» → «Обновления» показывает текущую версию, по запросу проверяет новую версию на GitHub и после подтверждения устанавливает подписанное обновление; документы, настройки, ключи и речевые компоненты сохраняются. Необязательная автопроверка после запуска по умолчанию выключена.
- The current version is shown in the sidebar. / Текущая версия показана в боковом меню.
- While the automatic check is off, a startup reminder at most once a month offers Check now or Enable auto-check. / Пока автопроверка выключена, при запуске не чаще раза в месяц появляется напоминание с кнопками «Проверить сейчас» и «Включить автопроверку».

## [v0.5.2] — 2026-10-09

[Release notes, validation and limits / проверка и ограничения](docs/releases/v0.5.2.md).

### Added

- A GitHub link at the bottom of the sidebar opens the author's profile in the default browser. / Ссылка GitHub внизу бокового меню открывает профиль автора в браузере по умолчанию.

### Fixed

- The Russian interface no longer shows the Settings item in the sidebar and the Settings page title in quotation marks. / В русском интерфейсе пункт «Настройки» в боковом меню и заголовок страницы настроек больше не взяты в кавычки.

## [v0.5.1] — 2026-10-07

[Release notes, validation and limits / проверка и ограничения](docs/releases/v0.5.1.md).

### Fixed

- The dictation indicator no longer disappears after the computer wakes from sleep (for example, after closing a laptop lid); a restart is no longer needed to bring it back. / Индикатор диктовки больше не пропадает после выхода компьютера из сна (например, после закрытия крышки ноутбука); перезапуск для его возврата больше не нужен.

### Documentation

- Added original Glagol 0.5.0 PNG screenshots: English synthesis, dictation and library in the README, plus Russian synthesis; both guides link to the bilingual gallery. / Добавлены оригинальные PNG Глагола 0.5.0: английские экраны озвучки, диктовки и библиотеки в README, а также русская озвучка; оба руководства ссылаются на двуязычную галерею.

## [v0.5.0] — 2026-09-24

[Release notes, validation and limits / проверка и ограничения](docs/releases/v0.5.0.md).

### Added

- English-first EN/RU interface, installer, tray, overlay, player and guides; first-launch language choice also appears after upgrading from 0.4.1. / EN-first интерфейс, установщик, трей, overlay, плеер и руководства; выбор EN/RU появляется и при первом обновлении с 0.4.1.
- Independent interface, dictation and synthesis languages, remembered models/voices per language, optional first-run speech setup. Existing profiles, keys and Russian voice are retained. / Независимые языки интерфейса, диктовки и озвучки, свои модели/голоса на язык, необязательная настройка речи; прежние профили, ключи и русский голос сохраняются.
- Local English Moonshine Small Streaming dictation in a separate native worker; hold/speak/release produces one final text. GigaAM and remote profiles retain their existing path. / Локальная английская диктовка Moonshine Small Streaming в отдельном нативном процессе; удержать/говорить/отпустить — один готовый текст. Путь GigaAM и серверов сохранён.
- Optional Silero English v3_en, four voices and English text handling, sharing the existing RU Python/PyTorch runtime. Adding English to a valid RU installation needs only a 57.2 MB model. Both models retain separate noncommercial acknowledgement and 30-day verification receipts. / Английская Silero v3_en, четыре голоса и свой адаптер текста с общим RU runtime: при исправной RU установке нужна только модель 57,2 МБ. Согласия и 30-дневные отметки проверки раздельны для обеих некоммерческих моделей.
- New synthesis records store speech language; old metadata, WAVs and backups remain readable. Speech components remain outside the installer and library backups. / Новые озвучки сохраняют язык; старые метаданные, WAV и бэкапы читаются. Речевые компоненты не входят в установщик и бэкапы библиотеки.

## [v0.4.1] — 2026-09-15

[Release notes, проверка и ограничения / validation and limits](docs/releases/v0.4.1.md).

### Changed
- **Быстрый первый запуск Silero / Faster first Silero synthesis.** После полной проверки Глагол сохраняет техническую отметку на 30 дней; повторный полный контроль выполняется раз в месяц, при изменении ключевых файлов или после ошибки worker. Экран озвучки заранее загружает модель, а worker остаётся в памяти до 15 минут простоя. / A full verification now leaves a 30-day technical receipt; Glagol checks again monthly, when key files change, or after a worker failure. The synthesis screen preloads the model and keeps the worker available for up to 15 idle minutes.
- **Понятная подготовка озвучки / Visible TTS preparation.** Пока Silero проверяет файлы или загружает модель, раздел «Озвучить» показывает статус, движущийся индикатор и ожидаемое время; недоступная кнопка подписана «Подготовка озвучки…». / While Silero verifies files or loads the model, Synthesize shows a status, moving indicator and timing guidance; the disabled action says “Preparing TTS…”.

## [v0.4.0] — 2026-09-13

Следующий публичный выпуск после 0.2.1; включает изменения непубликовавшейся 0.3.0. / Next public release after 0.2.1, including the unpublished 0.3.0 changes.
[Release notes, проверка и ограничения / validation and limits](docs/releases/v0.4.0.md).

### Added
- **Локальная озвучка Silero v5.5 / Offline Silero v5.5 TTS.** Пять русских голосов, образец голоса, прогресс и отмена. Модель (145,4 МБ) и CPU-движок (249,3 МБ) скачиваются отдельно из настроек с проверкой целостности и продолжением загрузки; можно выбрать уже скачанный точный файл модели. / Five Russian voices, voice preview, progress and cancellation. Download the model (145.4 MB) and CPU runtime (249.3 MB) separately from Settings with integrity checks and resume, or import the exact previously downloaded model.
- **Условия необязательного компонента / Optional component terms.** Установщик сообщает об отдельной лицензии Silero CC BY-NC-SA 4.0 для некоммерческого использования; включение требует явного подтверждения в настройках. Диктовка, включая офисный сервер, работает независимо. / The installer explains Silero's separate CC BY-NC-SA 4.0 noncommercial license; enabling it requires explicit acknowledgement in Settings. Dictation, including the office server, remains independent.

### Changed
- **Библиотека / Library.** Старые WAV и названия голосов сохраняются; новые записи используют Silero. Компоненты и подтверждение лицензии не включаются в резервную копию. / Existing WAV files and voice labels are preserved; new entries use Silero. Backups exclude downloaded components and license acknowledgement.

### Removed
- **SaluteSpeech.** Удалены облачная озвучка СберСалют, OAuth, настройки ключа и квоты TTS; старый ключ озвучки очищается отдельно от ключей диктовки. / Removed SaluteSpeech cloud TTS, OAuth, TTS key settings and quotas; the legacy TTS credential is cleaned up separately from dictation credentials.

### Fixed
- **Иконка при обновлении / Update icon.** Установщик обновляет ссылки на оригинальную иконку у существующих ярлыков. / The installer refreshes existing shortcuts to use Glagol's original icon.

## v0.3.0 — 2026-09-12 (локальная / unpublished)

### Changed
- **Собственная иконка / Original app icon.** Белый микрофон на красно-оранжевом фоне заменяет стандартную иконку Tauri в приложении и установщике; обновлены значок трея в покое, favicon и заголовок окна. / A white microphone on a red-orange background replaces the default Tauri app and installer icon; the idle tray icon, favicon and window title now use Glagol branding.

### Added
- **Локальная диктовка по желанию / Optional offline dictation.** GigaAM v3 E2E CTC и RNNT скачиваются из настроек вместе с нативным CPU-движком, без Python и увеличения установщика на размер моделей. Прогресс, отмена, продолжение, проверка SHA-256 и удаление неиспользуемых моделей. / Download GigaAM v3 E2E CTC or RNNT and the native CPU engine from Settings, with progress, cancellation, resume, SHA-256 verification and removal of unused models. Models are excluded from the installer.
- **Сервер организации / Organization server.** Отдельные профили и ключи для облака и общего офисного сервера; HTTP для частных IP и localhost, HTTPS для остальных адресов. / Separate cloud and office-server profiles and keys; private-IP/localhost HTTP and HTTPS endpoints supported.

### Fixed
- **Индикатор диктовки дожидается готовности микрофона.** Раньше пилюля
  показывала запись ещё до запуска захвата, из-за чего на Windows 11 речь,
  начатая по этому сигналу, могла терять первое слово. Теперь сначала показана
  «Подготовка микрофона…», а красная точка и полоски появляются после первого
  аудиопакета. Первые данные сохраняются целиком, отпускание клавиши во время
  подготовки отменяет попытку без распознавания, а отсутствие аудиоданных
  после открытия потока завершается ошибкой через 5 секунд.

## [v0.2.1] — 2026-07-19

### Fixed
- **Приложение больше не запускается в нескольких копиях.** Раньше повторный
  запуск ярлыка открывал ещё одну копию Glagol — каждая жила в трее и в
  диспетчере задач, и каждая при старте пыталась занять глобальную горячую
  клавишу диктовки (`Ctrl+Shift+Space`), из-за чего вторая копия либо не
  получала хоткей, либо перехватывала его у первой. Теперь работает только одна
  копия: повторный запуск возвращает уже открытое окно (в том числе из трея и из
  свёрнутого состояния) вместо создания нового процесса.

## [v0.2.0] — 2026-07-18

### Added
- **Диктовка (голосовой ввод)** — новый раздел «Диктовка» в меню. Удерживайте
  горячую клавишу, говорите, отпустите — распознанный текст вставляется в
  активное окно. На странице настраиваются:
  - **Режим вставки** — «Автовставка» (Ctrl+V автоматически) или «Только буфер
    обмена».
  - **Горячая клавиша** — по умолчанию `Ctrl+Shift+Space`; кнопка «Изменить»
    ловит нажатую комбинацию (с ручным вводом на случай, если комбинация не
    распозналась). Занятая другим приложением комбинация откатывается на
    прежнюю.
  - **Выбор микрофона** — системный по умолчанию или конкретное устройство;
    недоступное сохранённое устройство помечается.
  - **История диктовки** — по умолчанию выключена; хранит до 10 последних
    расшифровок с превью, раскрытием и кнопкой «Копировать». Кнопка «Очистить
    историю» удаляет накопленное.
  - **Надиктовано всего** — счётчик минут за всё время.
  - Распознавание через OpenAI-совместимый провайдер (ключ и адрес — в
    Настройки → «Диктовка (STT)»), работает без системного VPN.
- **Раздел «Диктовка» в руководстве пользователя** — краткое описание и единый
  список из семи известных ограничений (буфер, окна администратора, шумная
  среда, конфликт хоткея в Office и др.), билингва RU + EN.
- **Счётчик использования SaluteSpeech** (Настройки → «Использование
  SaluteSpeech»). Показывает потраченные символы за текущий месяц на
  бесплатном тарифе (200 000 символов/месяц) с прогресс-баром и
  локализованным названием месяца. Обновляется автоматически после
  каждой успешной озвучки.
- **Дружественные сообщения об ошибках SaluteSpeech** (closes #16). Сетевые
  сбои, истёкшие токены, превышение лимита, неверные credentials и
  ошибки сервера Сбера теперь показываются пользователю на русском с
  конкретной подсказкой что делать, вместо «`network error: ...`».

### Changed
- **Ошибка восстановления резервной копии больше не дублируется.**
  Toast «Этот файл не является корректной резервной копией Glagol»
  теперь идёт с конкретной причиной один раз, не дважды.
- **Правильные русские формы множественного числа** в счётчиках
  диалогов восстановления — «1 документ», «2 документа», «5 документов».

## [v0.1.0-rc.6] — 2026-05-20

### Added
- **Резервное копирование и восстановление библиотеки одним архивом**
  (Настройки → «Резервное копирование»).
  - Создание `.zip`-архива с базой данных, всеми аудиофайлами и манифестом.
  - Восстановление из архива с автоматической резервной копией текущего
    состояния перед перезаписью.
  - Поддержка переноса библиотеки между компьютерами без ручной работы с
    файлами.

### Fixed
- **Восстановление на Windows больше не падает с «file in use».**
  SQLite-соединение явно закрывается перед удалением `glagol.db` через
  `std::mem::replace`, что устраняет `ERROR_SHARING_VIOLATION` (os error
  32) на восстановлении.

## [v0.1.0-rc.5] — 2026-05-20

### Added
- **Inline-редактирование названий документов в Библиотеке.** Карандаш
  рядом с заголовком → click → редактирование, Enter сохраняет, Esc
  отменяет, blur коммитит. Поведение F2-rename из Проводника Windows.

### Changed
- **Имя инсталлятора и метка в «Программы и компоненты» с правильным
  регистром бренда.** Установщик теперь `Glagol_0.1.0_x64-setup.exe`
  (было `glagol_…`); запись в «Программах и компонентах» отображается
  как «Glagol».

### Removed
- **Настраиваемая папка библиотеки удалена.** Sprint 5b dual-root
  fallback не решал реальную user pain (управление местом на диске —
  файлы оставались на C: + добавлялись в новой папке). Возможно вернётся
  в Sprint 5c+ с физической миграцией файлов, если будет реальный сигнал.

## [v0.1.0-rc.4] — 2026-05-19

### Added
- NSIS Windows installer — per-user install (no admin elevation), MIT license
  acceptance step, customizable install location, optional Start Menu and
  Desktop shortcuts, language selector for English / Russian (PR #26).
- Pdfium PDF engine bundled inside the installer so PDF parsing works
  out-of-the-box in release builds without any extra download or system-wide
  Pdfium install (PR #26).
- GitHub Actions CI workflow on `windows-latest`: runs `cargo fmt` / `cargo
  clippy` / `cargo test`, `pnpm tsc --noEmit`, and a full `pnpm tauri build`
  on every PR and main-branch push. NSIS installer attached as a CI artifact
  for 14 days after each green run (PR #26).
- This `CHANGELOG.md` file — historical releases backfilled from Sprint master
  logs (PR #26).

## [v0.1.0-rc.3] — 2026-05-19

### Added
- **File input on the Synthesize page.** New «Выбрать файл» button opens a
  native file picker; selected files are parsed and their text loaded into
  the textarea, ready to synthesize (PR #24).
- **TXT parsing** with smart encoding detection — UTF-8 BOM, plain UTF-8, and
  legacy Windows-1251 (covers ~99% of real Russian `.txt` files).
- **Markdown parsing** with conservative defaults — bold / italic / link
  markup is stripped to plain text, code blocks are replaced with the
  placeholder «фрагмент кода», image alt-text is dropped, footnotes are
  collected and appended at the end under a «Сноски:» heading.
- **DOCX parsing** — paragraphs and tables are extracted; tables read row by
  row with cells joined by spaces. Headers, footers, comments, footnotes,
  tracked changes, and embedded images are skipped.
- **PDF parsing** via the Pdfium engine (same library Chromium uses).
  Scanned image-only PDFs are detected automatically and surface an OCR
  guidance dialog instead of loading an empty textarea.
- **File size limit** of 10 MB and **content limit** of 500 000 characters
  (Cyrillic-aware), both with friendly Russian-language error messages.

## [v0.1.0-rc.2] — 2026-05-18

### Added
- **Narration humaniser.** Text now flows naturally for SaluteSpeech instead
  of being read mechanically (PR #22):
  - URLs (e.g. `https://github.com/...`, `www.site.com`, bare domains like
    `github.com`) are pronounced as the single word «ссылка».
  - Email addresses are pronounced as the single word «email».
  - Common Russian abbreviations are expanded: `т.е.` → «то есть», `и т.д.`
    → «и так далее», `и т.п.`, `т.к.`, `т.н.`, `т.о.`, `и др.`, `и пр.`.
- Conservative bare-domain detection backed by a curated TLD whitelist so
  version numbers (`1.5`), filenames (`report.pdf`), and abbreviations
  (`т.е.`) are never mistaken for URLs.

## [v0.1.0-rc.1] — 2026-05-18

### Added
- **Persistent local library.** Every synthesised document is now saved
  automatically: a database row plus the WAV file land atomically in
  `%LOCALAPPDATA%\app.glagol.desktop\`, so closing and reopening the app
  brings everything back (PR #15-18).
- **Library page** lists every stored document, newest first, with native
  HTML5 audio playback streamed straight from the local cache via the Tauri
  asset protocol. Each row offers a one-click delete (row + file removed
  instantly) and a one-click export-to-disk (system Save As dialog).
- **Discriminated empty / loading / error states** on the Library page so
  the first visit, an empty library, and a backend hiccup all show clear
  guidance instead of a blank screen.
- **Synthesize page toast** after a successful synthesis offers a one-click
  jump straight to the Library page.

### Fixed
- **Ctrl+R no longer resets the credentials status.** Refreshing the dev
  WebView (or any future mount-time probe) used to map a valid stored key
  to "не настроен или не работает" if the network blipped during the
  Sberbank handshake. The probe now trusts the in-process auth cache and
  only contacts Sberbank when the user explicitly clicks «Проверить»
  (closes GitHub issue #15).

## [v0.1.0-alpha] — 2026-05-17

### Added
- **MVP synthesis pipeline** end-to-end (PR #11-13):
  - Paste Russian text on the Synthesize page, pick a voice, click «Озвучить
    и сохранить» — the text is split into chunks under the SaluteSpeech
    4000-character per-request limit, each chunk synthesised in turn, and
    the resulting WAV pieces joined into a single playable file.
  - Settings page for storing the SaluteSpeech Authorization Key. Stored in
    the Windows Credential Manager via `keyring-rs`, never written to
    config files or environment variables.
  - One-click test of the stored key against the real Sberbank OAuth
    endpoint.
- **Six native Russian voices** exposed in the picker: Наталья (default),
  Борис, Марфа, Тарас, Александра, Сергей.
- **TLS pinning** to the Russian Ministry of Digital Development root
  certificate (`НУЦ Минцифры`) — the embedded cert is the only trusted root
  for Sberbank calls.
- **Live progress** during long synthesis: per-chunk progress events drive a
  visible progress bar so the user can see «Озвучиваем фрагмент 5 из 12».
- **System Save As dialog** for choosing where the resulting WAV goes.

[Unreleased]: https://github.com/dimasiksuleyman-sudo/glagol/compare/v0.7.0...HEAD
[v0.7.0]: https://github.com/dimasiksuleyman-sudo/glagol/releases/tag/v0.7.0
[v0.6.1]: https://github.com/dimasiksuleyman-sudo/glagol/releases/tag/v0.6.1
[v0.6.0]: https://github.com/dimasiksuleyman-sudo/glagol/releases/tag/v0.6.0
[v0.5.2]: https://github.com/dimasiksuleyman-sudo/glagol/releases/tag/v0.5.2
[v0.5.1]: https://github.com/dimasiksuleyman-sudo/glagol/releases/tag/v0.5.1
[v0.5.0]: https://github.com/dimasiksuleyman-sudo/glagol/releases/tag/v0.5.0
[v0.4.1]: https://github.com/dimasiksuleyman-sudo/glagol/releases/tag/v0.4.1
[v0.4.0]: https://github.com/dimasiksuleyman-sudo/glagol/releases/tag/v0.4.0
[v0.2.1]: https://github.com/dimasiksuleyman-sudo/glagol/releases/tag/v0.2.1
[v0.2.0]: https://github.com/dimasiksuleyman-sudo/glagol/releases/tag/v0.2.0
[v0.1.0-rc.7]: https://github.com/dimasiksuleyman-sudo/glagol/releases/tag/v0.1.0-rc.7
[v0.1.0-rc.6]: https://github.com/dimasiksuleyman-sudo/glagol/compare/v0.1.0-rc.5...v0.1.0-rc.6
[v0.1.0-rc.5]: https://github.com/dimasiksuleyman-sudo/glagol/compare/v0.1.0-rc.4...v0.1.0-rc.5
[v0.1.0-rc.4]: https://github.com/dimasiksuleyman-sudo/glagol/compare/v0.1.0-rc.3...v0.1.0-rc.4
[v0.1.0-rc.3]: https://github.com/dimasiksuleyman-sudo/glagol/compare/v0.1.0-rc.2...v0.1.0-rc.3
[v0.1.0-rc.2]: https://github.com/dimasiksuleyman-sudo/glagol/compare/v0.1.0-rc.1...v0.1.0-rc.2
[v0.1.0-rc.1]: https://github.com/dimasiksuleyman-sudo/glagol/compare/v0.1.0-alpha...v0.1.0-rc.1
[v0.1.0-alpha]: https://github.com/dimasiksuleyman-sudo/glagol/releases/tag/v0.1.0-alpha
