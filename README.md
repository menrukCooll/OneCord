# OneCord — аналог Vencord для Discord Phoenix (Windows x64, Rust)

- **Без прав администратора (как Vencord):** `OneCordInstaller.exe` работает от обычного пользователя в `%LOCALAPPDATA%\Discord\phoenix-*` и `%APPDATA%\OneCord\dist`. Оригинальный `Discord.exe` переименовывается в `_Discord.exe` (полный аналог `app.asar` → `_app.asar` в Vencord), а на его место ставится лёгкий загрузчик.
- **Один автономный файл (`OneCordInstaller.exe`):** при нажатии **Установить** или **Обновить** сам скачивает свежий `onecord.dll` из GitHub Releases (или использует встроенный пакет оффлайн).
- **Внутри Discord:** 100% родная тема Discord. Чёрно-белый стиль только у верхнего баннера с надписью `OneCord` и гифкой Niko; клик по Niko перекрашивает только этот баннер в фиолетовый OneShot и обратно.
- **Окно установщика (`OneCordInstaller.exe`):** строгий чёрно-белый стиль, 4 кнопки (**Установить / Удалить / Восстановить / Обновить**).
