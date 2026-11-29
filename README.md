# Glagol

Offline English and Russian dictation and text-to-speech for Windows 10/11 x64.
Диктовка и озвучка на английском и русском для Windows 10/11 x64.

[English guide](USER_GUIDE.en.md) · [Руководство](USER_GUIDE.ru.md) · [MIT application](LICENSE) · [Security](SECURITY.md)

**Download Glagol / Скачать Глагол**
[Latest release and Windows x64 installer / Последний выпуск и установщик](https://github.com/dimasiksuleyman-sudo/glagol/releases/latest).
From 0.6.0, later versions install from Settings → General → Updates. / С 0.6.0 следующие версии ставятся из «Настройки» → «Общие» → «Обновления».

[Code signing policy](#code-signing-policy) · [Политика подписи кода](#политика-подписи-кода)

## English

### See Glagol

**Turn text into a recording.** English interface and English speech, with a
demonstration text ready to synthesize.

![Glagol 0.5.0: English text-to-speech with voice selection](docs/screenshots/0.5.0/synthesize-en.png)

**Dictate offline in English.** Select Moonshine Small Streaming; downloaded
models stay on your computer.

![Glagol 0.5.0: local English dictation with Moonshine Small Streaming](docs/screenshots/0.5.0/dictation-en.png)

**Keep recordings in your library.** Resume playback, adjust the speed and export
audio as WAV.

![Glagol 0.5.0: English library with a demonstration recording and audio player](docs/screenshots/0.5.0/library-en.png)

[View all 0.5.0 screenshots — synthesis, dictation and library, including Russian](docs/screenshots/0.5.0/README.md).

### Languages and speech

Choose **English / Русский** on first launch, including the first upgrade to 0.5.0.
Interface, dictation and synthesis languages are independent. Change the interface
in the app shell or Settings without restarting; change speech languages on their
own pages. Each language remembers its model and voice. New installs start with
local dictation. Upgrades retain modes, server addresses, credentials and voices.

- Hold `Ctrl+Shift+Space`, wait for the recording signal, speak, release, then receive
  the final text once. Auto-paste or clipboard only; optional history is off by default.
  Hesitation sounds ("uh", "um", «эм», «э-э») are removed from the text by default.
  Optionally dictate by holding Ctrl+Win, as in Wispr Flow. On Windows,
  both shortcuts insert directly in the focused text field in Glagol.
  Auto-paste into other apps briefly waits for the shortcut modifiers to clear. If they stay
  down or the target window is different at insertion, the text is available
  in the clipboard. Windows Search and Start also use clipboard fallback.
- Built-in recognition server: one computer with a graphics card serves Russian
  dictation to Glagol on office computers over the local network — speech stays in
  the office, connection by pasting a code, access key always required.
- English local dictation: Moonshine Small Streaming, native CPU runtime. Russian:
  GigaAM v3 CTC/RNNT on the processor or, optionally, the graphics card (Vulkan), with
  a selectable thread count and a one-click recommendation for the computer's hardware. Independent office-server and cloud profiles remain available.
  Choosing local recognition activates the selected model if its files are ready.
  Otherwise the settings show an action next to the mode selector.
- **GigaAM v4 ONNX.** Choose `GigaAM v4 · CTC ONNX (INT8)` for Russian offline dictation with punctuation on the CPU. The model and runtime download when selected. **Help → Switch dictation models** shows where to select v4 or switch back to v3 CTC.
- **Russian dictation → English text.** In a compatible Windows x64 build, import the optional OPUS-MT package under **Settings → Dictation → Translate dictation into English**. Glagol translates on the computer and delivers English using the usual shortcuts.
- Optional offline Qwen3-TTS synthesis (Apache 2.0, commercial use allowed): a lively
  voice with natural intonation for Russian and English, best with a graphics card;
  Glagol adapts to the card's memory and falls back to the processor.
- In **Organization server**, load and filter the model list or enter a model name.
  Glagol saves the profile only after the server accepts a short built-in audio test.
- Dictation settings show the last catalog check and its date for saved server and
  cloud models. Glagol also checks the active remote model at startup at most once
  a week. This check sends no audio.
- Optional offline Silero synthesis: v3_en with EN 0–3 (default EN 0), and v5.5 RU
  with Aidar, Baya, Kseniya, Xenia and Eugene. Voice preview, progress and cancellation.
- Numbers, amounts, dates and abbreviations are read as words in the right Russian
  case; your pronunciation dictionary («written as → read as», stress with «+») comes
  first; optional AI help for tricky numbers through any OpenAI-compatible service.
- Paste text or import TXT/MD/DOCX/PDF. PDF import keeps readable pages and
  warns about pages it skipped. Long documents use a sequential WAV pipeline.
  Library, rename, localized player, 0.5–2× playback, WAV export and backups.
  Existing recordings and their metadata remain usable.
- Settings in Dictation, Text to speech and General tabs; built-in Help with short steps,
  Show buttons that highlight the real control, and optional «Did you know?» tips.

### Install only the components you need

One compact installer, with English/Russian installation and removal. The language
selector starts from Windows' language, with English fallback. No speech weights,
speech ONNX runtime, Python/PyTorch or pronunciation dictionaries are bundled.
First-run speech setup can be skipped. Choosing a language never downloads files
or accepts a model license.

| Optional component | First download | With its shared runtime already installed |
|---|---:|---:|
| English dictation | 158.8 MB | 142.3 MB model |
| Russian dictation | 292.2–293.8 MB | 272.2–273.7 MB model |
| English Silero TTS | 306.5 MB | **57.2 MB model** |
| Russian Silero TTS | 394.8 MB | 145.4 MB model |

Sizes use decimal MB; the app accounts for installed files. Both Silero languages
share one 249.3 MB Python/PyTorch download. Allow 1.9 GB for initial Silero installation
and staging. No system Python, pip, CUDA or SAPI setup. Downloads support cancellation,
resume and integrity checks. Importing the exact model file is available when the
Silero server cannot be reached. Removing one model retains the shared runtime.

Silero retains a full-verification receipt for 30 days; changed key files, an expired
receipt or worker failure trigger a full check. Workers stay warm and unload after
15 idle minutes. Installed local speech works offline. Speech languages are selected
explicitly: mixed-language detection and translation are not provided locally.
A new installation starts with text to speech off; turn it on in Settings → Text to
speech when needed. If you only dictate, keep it off: Silero is then neither offered,
verified at startup nor preloaded, and the Synthesize page is hidden.

**Optional AI text preparation** can improve how numbers and abbreviations are read.
It is off by default. When enabled, the selected provider receives only short excerpts
around those expressions, up to a tenth of the text. Any OpenAI-compatible service
works: enter its address and key, and Glagol suggests a model and checks the connection
before saving. Silero synthesizes audio locally. See
[the guide](USER_GUIDE.en.md#reading-a-document) for preview and fallback.

### Licenses and data

Glagol is free and MIT licensed. Dictation can be used in organizations, subject to
each model/service's terms. Moonshine English streaming and GigaAM models are MIT.
**Both Russian and English Silero models are optional, noncommercial CC BY-NC-SA 4.0
components**, by Silero Team. Separate downloads do not waive those terms.
[Silero license](docs/third-party/Silero-LICENSE.txt) · [Moonshine notices](docs/third-party/Moonshine-LICENSE.txt).
Glagol is independent of its model and service providers. Cloud services have their
own terms and charges; no commercial TTS provider is integrated in this version.

Data stays in `%LOCALAPPDATA%\app.glagol.desktop\`: `glagol.db`, `audio_cache`,
`speech_models`, `tts_models`. Library backups exclude models, runtime, OS credentials
and Silero consent. User text, document names and old history are never translated
when changing the interface language. Daily logs (`logs`, kept 7 days) record timings,
hardware and errors, never speech, recognized text or keys; Settings → General → Diagnostics
opens the folder and offers an optional Detailed log.

### Code signing policy

**Planned, pending SignPath Foundation approval.** This policy covers only the
Windows installer built by GitHub Actions from this repository. The project
author and maintainer [dimasiksuleyman-sudo](https://github.com/dimasiksuleyman-sudo)
is the committer, reviews changes from contributors who cannot commit directly,
and manually approves each release signing request. All team members must use
multi-factor authentication (MFA) on GitHub and SignPath.

On approval, signed releases will carry this attribution.

> Free code signing provided by [SignPath.io](https://signpath.io/), certificate by [SignPath Foundation](https://signpath.org/)

Glagol collects no user data for the project. Local speech and documents are
processed on your device. If you choose an office or cloud provider, remote
dictation sends audio to that endpoint. If you enable AI text preparation, the
provider you choose receives short text excerpts. Those providers process
requests under their own terms and privacy policies.
[Glagol data handling](SECURITY.md#english) ·
[AITunnel](https://aitunnel.ru/privacy) · [ProxyAPI](https://proxyapi.ru/privacy) ·
[VseGPT](https://vsegpt.ru/privacy) · [GroqCloud](https://console.groq.com/docs/legal) ·
[RouterAI](https://routerai.ru/terms/privacy).

### Development and validation

Tauri 2, Rust, React 19, TypeScript, SQLite. `pnpm install --frozen-lockfile`,
`pnpm tauri build`. [Architecture](PROJECT_STRUCTURE.md), [contributing](CONTRIBUTING.md),
[Windows checks](docs/runbooks/windows-build.md), [TTS runtime](docs/local-tts-runtime.md),
[STT runtime](docs/local-dictation-runtime.md), [changelog](CHANGELOG.md).
Working with AI agents or forking: [AGENTS.md](AGENTS.md) is the workflow and
[docs/agents/handoff-prompt.md](docs/agents/handoff-prompt.md) a ready prompt to hand
a task to any agent without it reading the whole codebase.
Current implementation evidence and unperformed manual checks are recorded in the
[0.5.0 workstream](docs/workstreams/english-first/log.md). Synthetic audio tests are
not a listening-quality result. Direct Silero-origin delivery was unavailable from
the development machine; importing pinned files was exercised separately.

## Русский

### Как выглядит Глагол

**Превратите текст в запись.** Русский интерфейс и русская озвучка:
демонстрационная запись сохранена в библиотеку и доступна для экспорта.

![Глагол 0.5.0: русская озвучка текста с выбором голоса](docs/screenshots/0.5.0/synthesize-ru.png)

**Диктуйте на английском без интернета.** Выберите Moonshine Small Streaming;
скачанные модели остаются на компьютере. **Храните записи в библиотеке:**
продолжайте прослушивание, меняйте скорость и экспортируйте WAV.
Английские экраны диктовки и библиотеки показаны выше.

[Все скриншоты 0.5.0 — озвучка, диктовка и библиотека, включая русский интерфейс](docs/screenshots/0.5.0/README.md).

### Языки и речь

При первом запуске, включая первое обновление до 0.5.0, выберите **English / Русский**.
Языки интерфейса, диктовки и озвучки независимы. Интерфейс переключается в оболочке
или настройках без перезапуска; речь — на своей странице. Для каждого языка
сохраняются модель и голос. Новая установка начинает с локальной диктовки;
обновление сохраняет режимы, адреса серверов, ключи и голоса.

- Удерживайте `Ctrl+Shift+Space`, дождитесь сигнала записи, говорите и отпустите:
  готовый текст вставится один раз. Доступен режим буфера; история изначально выключена.
  Звуки-заминки («эм», «э-э», «uh», «um») по умолчанию убираются из текста.
  По желанию — диктовка по удержанию Ctrl+Win, как в Wispr Flow. В Windows
  оба хоткея вставляют текст прямо в активное поле Глагола.
  Автовставка в другие приложения недолго ждёт отпускания модификаторов. Если они остаются
  нажатыми или при вставке активно другое окно, текст доступен в буфере
  обмена. Для поиска Windows и «Пуска» также используется буфер.
- Встроенный сервер распознавания: один компьютер с видеокартой раздаёт русскую
  диктовку Глаголу на офисных компьютерах по локальной сети — речь не покидает офис,
  подключение вставкой кода, ключ доступа обязателен.
- Английская локальная диктовка: Moonshine Small Streaming, нативный CPU-runtime.
  Русская: GigaAM v3 CTC/RNNT на процессоре или, по выбору, на видеокарте (Vulkan),
  с настраиваемым числом потоков и рекомендацией под железо компьютера в один клик. Сохраняются отдельные офисный и облачный профили.
  При выборе локального распознавания готовая модель сразу становится активной.
  Если нужны файлы модели, действие появится рядом с выбором режима.
- **GigaAM v4 ONNX.** Выберите `GigaAM v4 · CTC ONNX (INT8)` для русской офлайн-диктовки с пунктуацией на CPU. Веса и движок скачиваются по выбору. **Справка → Переключить модель диктовки** показывает, где выбрать v4 или вернуться к v3 CTC.
- **Русская диктовка → английский текст.** В совместимой сборке Windows x64 импортируйте комплект OPUS-MT через **Настройки → Диктовка → Переводить диктовку на английский**. Глагол переводит на компьютере и вставляет английский текст по привычному хоткею.
- Необязательная офлайн-озвучка Qwen3-TTS (Apache 2.0, коммерческое использование
  разрешено): живой голос с естественной интонацией для русского и английского, лучше
  с видеокартой; Глагол подстраивается под её память и переходит на процессор.
- В режиме **«Сервер организации»** загрузите и отфильтруйте список моделей или
  введите имя. Глагол сохранит профиль после успешной проверки на встроенном аудио.
- В настройках диктовки видны результат и дата проверки сохранённой серверной или
  облачной модели. При запуске Глагол проверяет активную удалённую модель не чаще
  раза в неделю. Эта проверка не отправляет аудио.
- Необязательная офлайн-озвучка Silero: v3_en с EN 0–3 (по умолчанию EN 0) и
  v5.5 RU с Айдаром, Баей, Ксенией, Xenia и Евгением. Есть образец голоса, прогресс и отмена.
- Числа, суммы, даты и сокращения читаются словами в нужном падеже; раньше правил
  работает ваш словарь произношения («как написано → как читать», ударение «+»);
  по желанию — помощь ИИ со сложными числами через любой OpenAI-совместимый сервис.
- Текст или TXT/MD/DOCX/PDF. При импорте PDF Глагол сохраняет читаемые страницы
  и предупреждает о пропусках. Длинные документы озвучиваются последовательно в WAV.
  Библиотека, переименование, локализованный плеер, скорость 0.5–2×, экспорт и бэкапы.
  Старые записи и метаданные остаются доступны.
- Настройки на вкладках «Диктовка», «Озвучка» и «Общие»; встроенная «Справка» с короткими
  шагами, кнопкой «Показать», подсвечивающей нужный элемент, и подсказками «Знаете ли вы?».

### Только нужные компоненты

Один компактный установщик, установка и удаление на EN/RU. Начальный язык — по
Windows, резервный — английский. В установщике нет речевых весов, речевого ONNX-runtime,
Python/PyTorch и словарей произношения. Начальную настройку речи можно пропустить.
Выбор языка сам ничего не скачивает и не принимает лицензию.

| Необязательный компонент | Первая загрузка | Общий runtime уже установлен |
|---|---:|---:|
| Английская диктовка | 158,8 МБ | 142,3 МБ модель |
| Русская диктовка | 292,2–293,8 МБ | 272,2–273,7 МБ модель |
| Английская Silero | 306,5 МБ | **57,2 МБ модель** |
| Русская Silero | 394,8 МБ | 145,4 МБ модель |

МБ — десятичные; приложение учитывает установленные файлы. У обоих языков Silero
один runtime Python/PyTorch, 249,3 МБ загрузки. Для первой установки и временных
файлов освободите 1,9 ГБ. Системные Python, pip, CUDA и SAPI не нужны.
Есть отмена, продолжение и проверка загрузки, импорт точного файла модели при
недоступности сервера Silero. Удаление одной модели сохраняет общий runtime.

Отметка полной проверки Silero действует 30 дней; истечение срока, изменение
ключевых файлов или ошибка worker вызывают полный контроль. Прогретый worker
выгружается через 15 минут простоя. Установленная локальная речь работает без сети.
Язык выбирается явно; локального автоопределения смешанной речи и перевода нет.
Новая установка начинает с выключенной озвучкой; при необходимости включите её в
«Настройки» → «Озвучка». Если нужна только диктовка, оставьте её выключенной: Silero
не предлагается, не проверяется при запуске и не загружается заранее, экран
«Озвучить» скрыт.

**Необязательная ИИ-нормализация** помогает читать числа и сокращения. По умолчанию
она выключена. После включения выбранный провайдер получает короткие фрагменты рядом
с такими выражениями, не больше десятой части текста. Подходит любой
OpenAI-совместимый сервис: введите адрес и ключ, Глагол предложит модель и проверит
подключение перед сохранением. Silero создаёт аудио локально. Предпросмотр и запасной
режим описаны в [руководстве](USER_GUIDE.ru.md).

### Лицензии и данные

Глагол бесплатен, код — MIT. Диктовка доступна организациям с учётом условий
выбранной модели/сервиса. Moonshine English streaming и GigaAM — MIT.
**Обе модели Silero, русская и английская, — необязательные компоненты для
некоммерческого использования под CC BY-NC-SA 4.0**, Silero Team. Раздельная
загрузка не отменяет условий. [Лицензия](docs/third-party/Silero-LICENSE.txt),
[уведомления Moonshine](docs/third-party/Moonshine-LICENSE.txt). Глагол независим
от поставщиков. У облачных сервисов свои условия и тарифы; коммерческого TTS
в этой версии нет.

Данные: `%LOCALAPPDATA%\app.glagol.desktop\`: `glagol.db`, `audio_cache`,
`speech_models`, `tts_models`. Бэкап библиотеки не переносит модели, runtime,
OS-ключи и согласие Silero. При смене интерфейса тексты пользователя, названия
документов и прежняя история не переводятся. Ежедневные журналы (`logs`, хранятся
7 дней) содержат время этапов, сведения об оборудовании и ошибки, но не речь,
распознанный текст и ключи; «Настройки» → «Общие» → «Диагностика» открывает папку и
предлагает необязательный «Подробный журнал».

### Политика подписи кода

**Планируется, пока заявка в SignPath Foundation не одобрена.** Политика
охватывает только установщик Windows, собранный GitHub Actions из этого
репозитория. Автор и сопровождающий проекта
[dimasiksuleyman-sudo](https://github.com/dimasiksuleyman-sudo) может коммитить
напрямую, проверяет изменения участников без такого доступа и вручную
одобряет каждый запрос на подпись выпуска. Все участники команды обязаны
использовать многофакторную аутентификацию (MFA) в GitHub и SignPath.

После одобрения эта строка будет у подписанных выпусков.

> Free code signing provided by [SignPath.io](https://signpath.io/), certificate by [SignPath Foundation](https://signpath.org/)

Глагол не собирает пользовательские данные для проекта. В локальном режиме
речь и документы обрабатываются на устройстве. При выборе офисного или
облачного провайдера диктовка отправляет аудио на указанный сервер. Если
включить ИИ-подготовку текста, выбранный провайдер получает короткие фрагменты.
Провайдеры обрабатывают запросы по своим условиям и политикам конфиденциальности.
[Как Глагол работает с данными](SECURITY.md#русский) ·
[AITunnel](https://aitunnel.ru/privacy) · [ProxyAPI](https://proxyapi.ru/privacy) ·
[VseGPT](https://vsegpt.ru/privacy) · [GroqCloud](https://console.groq.com/docs/legal) ·
[RouterAI](https://routerai.ru/terms/privacy).

### Разработка и проверка

Версия исходников — **0.8.0**. Изменения описаны в [заметках о выпуске](docs/releases/v0.8.0.md).
Стек: Tauri 2, Rust,
React 19, TypeScript, SQLite. `pnpm install --frozen-lockfile`, `pnpm tauri build`.
[Архитектура](PROJECT_STRUCTURE.md), [вклад](CONTRIBUTING.md),
[проверки Windows](docs/runbooks/windows-build.md), [TTS runtime](docs/local-tts-runtime.ru.md),
[STT runtime](docs/local-dictation-runtime.md), [изменения](CHANGELOG.md).
Работа с ИИ-агентами и форки: процесс — [AGENTS.md](AGENTS.md), готовый промпт для
поручения задачи любому агенту без чтения всего кода —
[docs/agents/handoff-prompt.md](docs/agents/handoff-prompt.md).
Результаты 0.5.0 и недоступные ручные проверки — в [журнале](docs/workstreams/english-first/log.md).
Синтетические WAV не подтверждают качество на слух. Прямой сервер Silero с
машины разработки был недоступен; импорт закреплённых файлов проверен отдельно.

Available for contract work / Доступен для контрактной работы — Rust/Tauri,
voice/TTS/LLM applications: `kiss2tri@hotmail.com`.
