# Аудит приложения OpsDock

Дата анализа: 2026-06-08.

Цель документа: зафиксировать, что нужно добавить, улучшить или изменить в приложении после MVP-релиза, с фокусом на UX, верстку, настройки и недостающие продуктовые сценарии.

## Контекст проверки

Проверено:

- Кодовая база Tauri + React + Vite.
- Экраны `Projects`, `Servers`, `Files`, `Terminal`, `Presets`, `Import`, `Settings`.
- Browser preview на `http://127.0.0.1:1421`.
- Viewport `1280x720` и компактный viewport `390x844`.
- Команды:
  - `npm run build` - успешно, есть предупреждение Vite о крупном JS-бандле.
  - `npm test` - 11 frontend tests passed.
  - `cargo test` - 25 backend tests passed.

Вывод: базовый MVP рабочий, но интерфейс пока ощущается как технический прототип. Основные риски сейчас не в сборке, а в компоновке, навигации, состоянии загрузки, консистентности контролов и отсутствующей странице настроек.

## Приоритеты

### P0. Исправить перед следующим релизом

#### 1. Верстка `Servers`

Проблема:

- На стандартном окне `1280x720` таблица серверов не помещается в левую часть `content-grid`.
- Ряды `.server-row` наследуют `min-width: 820px`, а фактическая ширина таблицы около `608px`.
- В результате появляются горизонтальный скролл, обрезаются колонки `Projects` и `Updated`, экран выглядит сломанным.
- Правая detail-панель высокая, из-за нее страница становится выше viewport и начинает скроллиться целиком.

Что изменить:

- Пересобрать layout `Servers` отдельно от `Projects`, не переиспользовать таблицу с фиксированной шириной.
- Для серверов использовать компактные колонки: `Server`, `Host`, `Auth`, `Projects`, `Last check`.
- В узких состояниях заменять табличный вид на список карточек/строк с двумя уровнями текста.
- Зафиксировать высоту рабочей области: `height: 100vh`, отдельный scroll внутри списка и detail-панели.
- Detail-панель должна иметь собственный `overflow: auto`, чтобы действия `Test SSH`, `Edit`, `Delete` не уезжали за пределы видимой области.

Критерий готовности:

- На `1280x720` экран `Servers` не имеет горизонтального скролла в основном сценарии.
- Все действия справа видимы или доступны внутри локального scroll detail-панели.
- На узком окне таблица не остается фиксированной ширины `820px`.

#### 2. Sidebar при скролле

Проблема:

- Sidebar участвует в общем scroll страницы.
- На `Servers` при прокрутке верхняя часть навигации уезжает вверх, активный экран может оказаться частично скрытым.
- На компактном viewport навигация превращается в двухколоночный блок над контентом и тоже уезжает при scroll.

Что изменить:

- На desktop сделать sidebar sticky/fixed: `position: sticky; top: 0; height: 100vh`.
- Разделить scroll: sidebar отдельно, workspace отдельно.
- Runtime/storage card оставить закрепленной внизу sidebar.
- Для компактного окна заменить текущую двухколоночную навигацию на верхний tab bar или collapsible navigation.

Критерий готовности:

- При прокрутке контента sidebar остается видимым.
- Активный пункт навигации всегда виден.
- Runtime/storage status не перекрывает пункты меню.

#### 3. `Files`: нет индикатора открытия файла

Проблема:

- Для загрузки директории есть состояние `Loading directory`.
- Для открытия файла через `readMutation` нет отдельного видимого состояния.
- Если чтение файла долгое, пользователь не понимает, что происходит.
- Правая панель может показывать прежний файл или `No file selected`, пока идет чтение нового файла.

Что изменить:

- Добавить состояние `Opening file...` в editor panel при `readMutation.isPending`.
- Сохранять выбранный path отдельно от `openFile`, чтобы подсветка строки появлялась сразу после клика.
- Блокировать повторные клики по файлам во время чтения или показывать per-row spinner.
- Если чтение завершилось ошибкой, показывать ошибку в правой панели, а не только общий banner.

Критерий готовности:

- При клике на файл справа сразу виден loading indicator.
- Пользователь видит, какой файл открывается.
- Ошибка чтения не выглядит как "ничего не произошло".

#### 4. `Files`: toolbar и редактор

Проблема:

- На `1280x720` toolbar в файловой панели обрезает кнопку `Refresh`.
- Состояние сохранения есть только на кнопке `Save`, но нет dirty-state.
- Нет предупреждения для потенциально чувствительных файлов вроде `.env`.
- Нет явного поведения для conflict/stale версии, кроме error banner.

Что изменить:

- Сделать toolbar адаптивным: project select на первой строке, навигационные кнопки справа или на второй строке.
- Добавить dirty indicator: `Unsaved changes`.
- Отключать `Save`, если файл не изменен.
- Добавить предупреждение при открытии `.env`, `.pem`, `.key`, `id_rsa`, `secrets.*`.
- Для conflict показывать отдельный state: `Remote file changed`, с действиями `Reload`, `Keep local draft`, `Copy draft`.
- Добавить `Reload file` для открытого файла.

Критерий готовности:

- Toolbar не обрезает текст и кнопки.
- Save доступен только при изменениях.
- При работе с `.env` пользователь видит явное предупреждение.

#### 5. `Settings` сейчас placeholder

Проблема:

- `Settings` есть в навигации и в product spec, но экран показывает только `Next stage / Settings`.
- Пользователь ожидает настройки приложения, SSH, файлов, терминала, проверок и внешнего вида.

Что изменить:

- Реализовать полноценную страницу `Settings`.
- Минимальная версия может хранить настройки локально, но интерфейс должен быть настоящим, не placeholder.
- Если backend persistence не готова, допустим первый этап через local state/web fallback, но в desktop версии лучше добавить persisted settings.

Критерий готовности:

- Пункт `Settings` ведет на рабочую страницу с разделами и контролами.
- Настройки, влияющие на UX, реально применяются хотя бы в текущей сессии.

### P1. Сильно улучшит качество продукта

#### 6. Dropdown'ы и form controls

Проблема:

- Сейчас используются native `<select>` с `appearance: auto`.
- На темной теме dropdown'ы выглядят системно и не совпадают с остальным UI.
- Checkbox в `Presets` визуально выбивается из общего стиля.
- Кнопки верхней панели имеют слишком общие accessible names: например `Server` вместо `Add server`.

Что изменить:

- Ввести shared-компоненты:
  - `Select` или `Combobox`.
  - `Checkbox`.
  - `TextField`.
  - `ToolbarButton`.
  - `IconButton`.
- Для dropdown'ов добавить единые состояния: hover, focus, disabled, error, loading.
- Добавить стрелку через lucide/icon CSS, а не системную отрисовку.
- Переименовать topbar action labels: `Add project`, `Add server`.

Критерий готовности:

- Все select controls выглядят одинаково на `Projects`, `Files`, `Terminal`, `Presets`, forms.
- Keyboard navigation и focus states сохранены.
- Accessible names не конфликтуют с навигацией и таблицами.

#### 7. Шрифт, тема и визуальная система

Проблема:

- `index.css` содержит несколько последовательных слоев темы: базовая светлая тема, затем dark theme, затем strict IDE refinement.
- Из-за переопределений дизайн выглядит не как цельная система, а как набор правок поверх правок.
- Шрифт выглядит тяжеловато в заголовках и строках таблиц.
- Плотность интерфейса местами хорошая, но spacing и размеры не всегда согласованы.

Что изменить:

- Пересобрать CSS tokens в один слой:
  - colors;
  - spacing;
  - radius;
  - typography;
  - controls;
  - panels;
  - tables/lists.
- Выбрать один основной UI font stack:
  - предпочтительно `Inter`, если он реально подключен;
  - fallback: `Segoe UI Variable`, `Segoe UI`, `system-ui`.
- Для code/terminal оставить отдельный mono stack: `Cascadia Mono`, `JetBrains Mono`, `Consolas`, monospace.
- Уменьшить font-weight заголовков строк с `700` до `600/650`.
- Проверить кодировку разделителя: в браузере middle dot отображается корректно, но в терминальном выводе PowerShell он виден как `В·`; если это повторится в packaged app, заменить на CSS/HTML entity или ASCII separator.

Критерий готовности:

- В CSS нет конкурирующих тем, которые переопределяют одни и те же selectors в нескольких местах.
- Типографика выглядит одинаково на всех экранах.
- Text contrast и focus states проходят ручную проверку.

#### 8. Навигационные действия в `Projects`

Проблема:

- В detail-панели проекта есть кнопки `Files` и `Shell`, но они сейчас не выполняют переход.
- Пользователь ожидает, что `Files` откроет файловый экран выбранного проекта, а `Shell` откроет терминал для него.

Что изменить:

- Подключить `Files` к переходу на экран `Files` с текущим `selectedProjectId`.
- Подключить `Shell` к переходу на `Terminal` с текущим `selectedProjectId`.
- Можно добавить query-like state в UI store, если потребуется будущая глубокая навигация.

Критерий готовности:

- Нажатие `Files` открывает файловый браузер выбранного проекта.
- Нажатие `Shell` открывает terminal screen с выбранным проектом.

#### 9. Health checks и refresh semantics

Проблема:

- В backend есть `health_run_all_checks`, но в UI нет понятного действия для запуска всех проверок.
- Глобальная кнопка refresh сейчас инвалидирует queries, но не объясняет, что именно обновляется.
- Пользователь может спутать refresh данных и запуск реальных SSH/HTTP health checks.

Что изменить:

- Разделить действия:
  - `Refresh data` - перечитать локальные данные.
  - `Run checks` - запустить health checks.
- На `Projects` добавить `Check all`.
- Показывать progress для check all: сколько проектов проверено, сколько осталось.
- В detail-панели показывать дату последней проверки и источник статуса.

Критерий готовности:

- Пользователь понимает разницу между обновлением списка и запуском проверок.
- Массовая проверка не выглядит как зависание приложения.

#### 10. Domain и Payment UI

Проблема:

- `PaymentItem` и `DomainItem` есть в моделях, SQLite, YAML import/export и health logic.
- Но в UI нет управления доменами, SSL expiry и платежами.
- Нет Tauri commands для прямого CRUD управления этими сущностями через интерфейс.

Что изменить:

- Добавить секции в Project detail:
  - Domains: hostname, registrar, SSL expires, linked payment.
  - Payments: type, due date, amount, currency, provider.
- Добавить CRUD commands:
  - `domains_list`, `domain_save`, `domain_delete`.
  - `payments_list`, `payment_save`, `payment_delete`.
- Добавить формы редактирования доменов и платежей.
- В project status показывать, какой именно domain/payment вызвал warning.

Критерий готовности:

- Пользователь может создать и исправить domain/payment warning без YAML import.
- Health status объясняет причину предупреждения.

### P2. Улучшения после стабилизации UX

#### 11. Import/Export

Что улучшить:

- Добавить file picker для открытия и сохранения YAML.
- Добавить список последних импортов/экспортов.
- Добавить restore-from-backup UI.
- Добавить diff/conflict view перед apply.
- Показывать путь backup после import apply с действием `Open location`.

#### 12. Presets

Что улучшить:

- Добавить переменные/шаблоны как inline helper рядом с `Command template`.
- Добавить preview diff: raw template vs rendered command.
- Добавить категории preset'ов.
- Добавить duplicated preset action.
- Улучшить confirmation flow, чтобы опасная команда явно показывала host/project/cwd.

#### 13. Terminal

Что улучшить:

- Настройка scrollback.
- Настройка font size.
- Reconnect/reopen last session.
- Copy selected text.
- Clear buffer.
- Показывать host/user/project в status bar.

#### 14. Производительность и сборка

Проблема:

- `npm run build` проходит, но Vite предупреждает о JS chunk около `646 KB`.

Что изменить:

- Рассмотреть code splitting по экранам:
  - Terminal/xterm грузить только при открытии `Terminal`.
  - Import/YAML tooling грузить только при открытии `Import`.
- Проверить, не попадают ли лишние dev-only зависимости в bundle.

Критерий готовности:

- Основной chunk ниже warning threshold или warning осознанно подавлен после анализа.

## Что должно быть в Settings

### 1. Appearance

Нужные настройки:

- Theme: `System`, `Dark`, `Light`.
- UI density: `Comfortable`, `Compact`.
- UI font size.
- Terminal font size.
- Terminal font family.
- Accent color.
- Reduce motion.

Зачем:

- Закрывает проблему некрасивого/неподходящего шрифта.
- Позволяет пользователю настроить плотность под маленькое окно.

### 2. SSH and Security

Нужные настройки:

- Default SSH user.
- Default SSH port.
- Default private key path.
- SSH connection timeout.
- Preferred auth method: key, agent, password.
- SSH agent status.
- Known fingerprints list.
- Credential refs list.
- Redaction patterns for logs and command output.
- Clear stored credential action.

Зачем:

- Приложение работает с серверами и секретами; эти настройки должны быть видимыми и управляемыми.

### 3. Files and Editor

Нужные настройки:

- Max text preview size.
- Show hidden files.
- Confirm before opening secret-looking files.
- Secret filename patterns.
- Default line wrap.
- Tab size.
- Read-only mode for protected paths.
- Backup directory name.
- Keep backups count or retention days.

Зачем:

- Files screen работает с удаленными файлами, включая `.env`; без настроек это слишком рискованный сценарий.

### 4. Health Checks

Нужные настройки:

- HTTP timeout.
- SSH timeout.
- SSL expiry warning threshold in days.
- Payment due warning threshold in days.
- Enable/disable payment checks.
- Enable/disable SSL checks.
- Optional scheduled checks.
- Notification preference for warnings.

Зачем:

- Сейчас thresholds зашиты в backend behavior. Пользователь должен управлять тем, что считается warning.

### 5. Terminal and Presets

Нужные настройки:

- Default shell command if supported.
- Terminal scrollback lines.
- Default command timeout.
- Require confirmation for all project-scoped presets.
- Store command history: on/off.
- Command history retention.
- Redact output before display: always on, but patterns configurable.

Зачем:

- Presets могут выполнять опасные команды, поэтому confirmation policy и retention должны быть явными.

### 6. Import, Export and Backups

Нужные настройки:

- Database path display.
- Backup path display.
- Export default location.
- Include/exclude optional metadata in export.
- Restore from backup.
- Reset demo data.
- Validate YAML before apply by default.

Зачем:

- Import/export уже есть, но backup/restore пока не закрыт как пользовательский workflow.

### 7. Diagnostics

Нужные настройки:

- App version.
- Tauri/runtime status.
- Storage status.
- Database path.
- Last error summary.
- Open logs.
- Export diagnostics bundle.

Зачем:

- Для desktop-инструмента администрирования важно быстро понять, где лежат данные и почему что-то не работает.

## Предлагаемый порядок работ

1. Исправить layout shell: sticky sidebar, workspace scroll, detail panel scroll.
2. Исправить `Servers` responsive layout и убрать фиксированную ширину таблицы.
3. Исправить `Files`: loading при открытии файла, toolbar, dirty state, secret-file warning.
4. Реализовать минимальный `Settings` screen с Appearance, SSH/Security, Files/Editor.
5. Ввести shared form controls и заменить native-looking dropdown'ы.
6. Подключить быстрые переходы `Projects -> Files` и `Projects -> Shell`.
7. Добавить `Check all` и понятную семантику refresh.
8. Добавить UI для Domains и Payments.
9. Разобрать CSS-тему и типографику в единую дизайн-систему.
10. После UX-стабилизации заняться code splitting и release hardening.

## Definition of Done для UX-стабилизации

- На `1280x720` основные экраны не выглядят обрезанными.
- Sidebar не исчезает при scroll.
- Все долгие операции имеют visible pending state.
- Все dropdown'ы и form controls выглядят как часть одной системы.
- `Settings` не placeholder.
- Пользователь может понять причину warning по project status.
- Пользователь может управлять доменами, платежами и базовыми thresholds без YAML.
- `npm run build`, `npm test`, `cargo test` проходят после изменений.
