# Архитектура OneCord (Discord Phoenix, Windows x64, Rust)

## 1. Установка без прав администратора (по модели Vencord)
1. Пользователь запускает один файл **`OneCordInstaller.exe`** от обычного пользователя (без UAC и без записи в реестр `HKLM`).
2. При нажатии **Установить** установщик:
   - Проверяет свежий релиз `onecord.dll` на GitHub Releases (`menrukCooll/OneCord`) или распаковывает встроенную версию в `%APPDATA%\OneCord\dist`.
   - Внутри пользовательской папки `%LOCALAPPDATA%\Discord\phoenix-*` переименовывает оригинальный `Discord.exe` в `_Discord.exe` (аналог `app.asar` → `_app.asar` в Vencord) и записывает на место `Discord.exe` лёгкий загрузчик (`onecord-launcher.exe`).
3. При любом обычном запуске Discord (ярлык, `discord://`, автозапуск, self-restart после обновления) запускается прослойка `Discord.exe`, которая:
   - Запускает `_Discord.exe` в состоянии `CREATE_SUSPENDED`.
   - Внедряет `%APPDATA%\OneCord\dist\onecord.dll` через `QueueUserAPC(LoadLibraryW)`.
   - Возобновляет поток `_Discord.exe` и сразу завершается (0 фоновых процессов).
4. После автообновления Discord Phoenix (когда появляется новая папка `phoenix-2.0.xxxxx`) пользователь нажимает **Восстановить (Repair)** в `OneCordInstaller.exe` — также без прав администратора.
5. При нажатии **Удалить (Uninstall)** прослойка удаляется, `_Discord.exe` возвращается в `Discord.exe`, а `%APPDATA%\OneCord\dist` очищается.

## 2. Железное правило стилей
- Внутри Discord Phoenix тема клиента **никогда не меняется** — вся секция `Settings -> ONECORD` использует родную палитру Discord.
- Чёрно-белый стиль внутри Discord только у верхнего баннера `OneCord` + гифки Niko; клик по Niko перекрашивает **только этот баннер** в фиолетовую тему OneShot и обратно.
- Окно `OneCordInstaller.exe` выполнено в строгом чёрно-белом стиле.
