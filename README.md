# OneCord

Нативный клиентский мод на **Rust** для нового клиента **Discord Phoenix (Windows x64)**, вдохновлённый архитектурой и удобством **Vencord** и **Sunbird**.

OneCord работает непосредственно внутри процесса Discord без Electron, Node.js, фоновых служб и скрытого сбора данных.

---

## Основные возможности

- **Нативное ядро на Rust:** минимальное потребление оперативной памяти и нулевая нагрузка в простое; встроенный движок QuickJS поднимается только при включении пользовательских JS-плагинов.
- **Никаких фоновых процессов:** мод запускается вместе с самим Discord и выгружается при его закрытии.
- **Привычный установщик (`OneCordInstaller.exe`):** графический интерфейс с кнопками **Установить**, **Удалить**, **Восстановить** и **Обновить**, поддержкой автопоиска `%LOCALAPPDATA%\Discord\phoenix-*` и двумя режимами работы:
  - **IFEO-редирект** (по умолчанию) — не изменяет файлы Discord, переживает обновления клиента и не затрагивает классическую Electron-версию Discord.
  - **Патч `Discord.exe`** — с автоматическим созданием резервной копии оригинала.
- **Нативная интеграция в настройки:** раздел **ONECORD** (`OneCord`, `Plugins`, `Themes`, `Updater`, `Backup & Restore`) встраивается прямо в настройки Discord без изменения оформления самого клиента. Верхний баннер выполнен в строгом чёрно-белом стиле, а клик по Niko переключает его в фиолетовую тему **OneShot**.
- **Приватность и локальность:** все настройки, кэш и логи хранятся локально в `%APPDATA%\OneCord` без телеметрии, аналитики и облачных сервисов.
- **Fail-safe защита:** при выходе несовместимого early-access билда Discord Phoenix проблемный хук безопасно отключается, позволяя клиенту запуститься без сбоев. Доступен также запуск с флагом `--onecord-safe-mode`.

---

## Встроенные функции и плагины

- **Сообщения и приватность:** `MessageLogger` (локальное сохранение удалённых и отредактированных сообщений с ограниченным кэшем памяти), `NoTrack` (блокировка `science`, `metrics` и Sentry), `ClearURLs`, `SilentTyping`, `NoReplyMention`, `SendTimestamps`, `ViewRaw`, `ValidReply`.
- **Клиентские улучшения и интерфейс:** `FakeNitro`, `ShowHiddenChannels`, `ShowHiddenThings`, `MemberCount`, `ReadAllNotificationsButton`, `PlatformIndicators`, `CallTimer`, `CopyUserURLs`, `FixSpotifyEmbeds`, `HideAttachments`.

---

## Установка (для пользователей)

Установка Rust или средств разработки не требуется:

1. Скачайте актуальный архив `OneCord-Windows-x64.zip` из раздела **Releases** (или из артефактов **GitHub Actions**).
2. Распакуйте все файлы (`OneCordInstaller.exe`, `onecord-launcher.exe`, `onecord.dll`) в одну папку.
3. Запустите **`OneCordInstaller.exe` от имени администратора**, выберите найденный билд Discord Phoenix и нажмите **Установить**.
4. Запускайте Discord обычным ярлыком.

---

## Структура проекта

- `crates/sdk` — общие типы, каталог встроенных плагинов, система прав `// @permissions` и токены оформления.
- `crates/core` — сигнатурный поиск якорей, fail-safe хуки, нативные сетевые фильтры, ограниченный кэш `MessageLogger` и конфигурация.
- `crates/runtime` — ленивый QuickJS-рантайм для пользовательских JS-плагинов.
- `crates/loader` (`onecord.dll`) — точка входа внутри процесса Discord Phoenix.
- `crates/launcher` (`onecord-launcher.exe`) — лёгкий загрузчик для ветки Phoenix.
- `crates/installer` (`OneCordInstaller.exe`) — графический и консольный установщик.
- `crates/tools` — утилита для проверки SHA-256 и поиска якорей в локальном `Discord.exe`.

---

## Важные примечания

- Модификация клиента нарушает Условия использования Discord (Terms of Service) — используйте на своё усмотрение.
- Из-за механизма нативной инъекции и настройки IFEO защитник Windows может выдавать ложное срабатывание на неподписанные сборки.

---

## Благодарности и лицензия

Проект распространяется под лицензией **GPL-3.0-or-later**. При проектировании учитывались наработки открытых проектов:
- [Vencord](https://github.com/Vendicated/Vencord) (`GPL-3.0-or-later`)
- [Sunbird](https://github.com/sunbird-tools/sunbird) (`EUPL-1.2`)
- [ProtonnCord Phoenix](https://github.com/ProtonDev-sys/protonncord-phoenix) (`GPL-3.0`)
- [Vencord-Phoenix](https://github.com/Swagi-REDACTED/Vencord-Phoenix) (`GPL-3.0`)
