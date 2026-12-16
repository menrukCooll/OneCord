# План работ OneCord

1. **Каркас и дизайн (выполнено):** `ARCHITECTURE.md`, `ROADMAP.md`, `Cargo.toml`, 7 крейтов (`sdk`, `core`, `runtime`, `loader`, `launcher`, `installer`, `tools`), `types/onecord.d.ts`, стартовые `plugins/`, `preview/OneCord-Preview.html`, CI-сборка `.github/workflows/release.yml`.
2. **MVP под Phoenix `2.0.101321`:** сканирование локального `Discord.exe` через `onecord-tools`, привязка `retour`/`minhook` к реальным якорям `.data.rel.ro` / `ReqwestTransport::send`, проверка IFEO-инъекции и `MessageLogger` + `NoTrack` + `SilentTyping` + `ClearURLs` + `NoReplyMention`.
3. **Нативный UI (GPUI) и массовые плагины:** встраивание `Settings → ONECORD`, рендер `niko-roomba.gif` + переключение темы OneShot, порт `FakeNitro`, `SendTimestamps`, `ViewRaw`, `ShowHiddenThings`, нативные темы и `Updater` с проверкой SHA-256.
4. **Релиз без Rust для обычных пользователей:** публикация готового `OneCordInstaller.exe` через GitHub Actions Releases.
