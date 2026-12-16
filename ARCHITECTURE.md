# Архитектура OneCord (Discord Phoenix, Windows x64, Rust)

## 1. Правило стилей (строго)
1. **Внутри самого Discord Phoenix тема клиента никогда не меняется:**
   - Секция `Settings -> ONECORD` (`OneCord`, `Plugins`, `Themes`, `Updater`, `Backup & Restore`), переключатели, ссылки, кнопки `Quick Actions` и карточки плагинов используют 100% родной стиль Discord (как в оригинальном Vencord).
   - **Чёрно-белый стиль внутри Discord применяется только к верхнему баннеру-плашке** на странице `OneCord Settings` (слева надпись `OneCord`, справа анимированная гифка Niko на Roomba).
   - Клик по гифке Niko перекрашивает **только этот баннер** из чёрно-белого в фиолетовую тему OneShot (с цветным Niko) и обратно. Остальной Discord остаётся полностью нетронутым.
2. **Окно установщика и обновления (`OneCordInstaller.exe`):**
   - Отдельное окно, которое открывается после запуска `.exe` (**Установить / Удалить / Восстановить / Обновить**), выполнено в строгом чёрно-белом стиле.

## 2. Компоненты Cargo Workspace
- `crates/sdk`: общие типы, каталог из 20 встроенных плагинов Vencord, права `// @permissions`, токены `BannerStyleMode` (только для баннера с гифкой) и `INSTALLER_PALETTE` (только для окна `.exe`).
- `crates/core`: сигнатурные локаторы без жёстких оффсетов, fail-safe хуки Gateway (`.data.rel.ro`), HTTP (`ReqwestTransport::send`, `SendFuture::poll`), `SocketSink`, нативные фильтры (`NoTrack`, `SilentTyping`, `ClearURLs`, `NoReplyMention`), ограниченный кэш `MessageLogger`, атомарное сохранение `settings.json`, локальный `Backup & Restore`, манифест совместимости по SHA-256.
- `crates/runtime`: ленивый `rquickjs` (0 МБ и 0% CPU, пока JS-плагины выключены).
- `crates/loader` (`onecord.dll`): безопасный `DllMain` без работы в loader lock, `catch_unwind` на границах FFI и режим `--onecord-safe-mode`.
- `crates/launcher` (`onecord-launcher.exe`): `CreateProcessW(CREATE_SUSPENDED | DEBUG_ONLY_THIS_PROCESS)` + `QueueUserAPC(LoadLibraryW)` + `DebugActiveProcessStop` + `ResumeThread`. Инжектит только при `distribution = "phoenix"`, не трогает Electron `app-1.0.*`, сразу завершается (0 фоновых процессов).
- `crates/installer` (`OneCordInstaller.exe`): строгий ч/б GUI (`eframe`/`egui`) с покадровой анимацией `niko-roomba.gif` + CLI, 4 кнопки (**Установить / Удалить / Восстановить / Обновить**), режимы **IFEO** (по умолчанию) и **Патч Discord.exe с бэкапом**.
- `crates/tools`: утилита инспекции локального `Discord.exe` (SHA-256 и проверка якорей).
