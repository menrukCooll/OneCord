use crate::permissions::PluginPermission as P;
use crate::plugin::{PluginCategory as C, PluginDescriptor};
use std::collections::BTreeSet;

fn pset(items: &[P]) -> BTreeSet<P> {
    items.iter().copied().collect()
}

pub fn builtin_plugins() -> Vec<PluginDescriptor> {
    vec![
        PluginDescriptor { id: "Settings".into(), name: "Settings".into(), description: "Интегрирует секцию ONECORD в нативные настройки Discord Phoenix без изменения темы Discord.".into(), category: C::Core, permissions: pset(&[P::Ui]), default_enabled: true, required: true },
        PluginDescriptor { id: "CrashHandler".into(), name: "CrashHandler".into(), description: "Защита от падений (fail-safe): безопасно отключает несовместимый хук при обновлении Phoenix.".into(), category: C::Core, permissions: pset(&[P::Hooks]), default_enabled: true, required: true },
        PluginDescriptor { id: "NoTrack".into(), name: "NoTrack".into(), description: "Полностью отключает телеметрию Discord (science, metrics, Sentry) и сбор аналитики.".into(), category: C::Privacy, permissions: pset(&[P::Http, P::Hooks]), default_enabled: true, required: false },
        PluginDescriptor { id: "MessageLogger".into(), name: "MessageLogger".into(), description: "Сохраняет удалённые и отредактированные сообщения локально с ограниченным кэшем ОЗУ.".into(), category: C::Messages, permissions: pset(&[P::Gateway, P::Messages, P::Ui]), default_enabled: true, required: false },
        PluginDescriptor { id: "FakeNitro".into(), name: "FakeNitro".into(), description: "Отправка кастомных эмодзи и стикеров с других серверов, локальные клиентские функции Nitro.".into(), category: C::Nitro, permissions: pset(&[P::Messages, P::Ui, P::Hooks]), default_enabled: true, required: false },
        PluginDescriptor { id: "ClearURLs".into(), name: "ClearURLs".into(), description: "Автоматически вырезает UTM, fbclid, si и прочие трекеры из ссылок.".into(), category: C::Privacy, permissions: pset(&[P::Messages, P::Hooks]), default_enabled: true, required: false },
        PluginDescriptor { id: "SilentTyping".into(), name: "SilentTyping".into(), description: "Скрывает статус «печатает...» от других пользователей в каналах и ЛС.".into(), category: C::Privacy, permissions: pset(&[P::Http, P::Hooks]), default_enabled: false, required: false },
        PluginDescriptor { id: "NoReplyMention".into(), name: "NoReplyMention".into(), description: "По умолчанию отключает упоминание (пинг) при ответе на сообщение.".into(), category: C::Messages, permissions: pset(&[P::Messages, P::Hooks]), default_enabled: false, required: false },
        PluginDescriptor { id: "SendTimestamps".into(), name: "SendTimestamps".into(), description: "Вставка локальных меток времени Discord (<t:unix:R>) через команду /timestamp.".into(), category: C::Messages, permissions: pset(&[P::Commands, P::Messages]), default_enabled: true, required: false },
        PluginDescriptor { id: "ViewRaw".into(), name: "ViewRaw".into(), description: "Просмотр исходного JSON и сырого Markdown любого сообщения.".into(), category: C::Utility, permissions: pset(&[P::Messages, P::Ui]), default_enabled: true, required: false },
        PluginDescriptor { id: "ShowHiddenChannels".into(), name: "ShowHiddenChannels".into(), description: "Отображает скрытые каналы сервера (название, тему и права) без доступа к переписке.".into(), category: C::Interface, permissions: pset(&[P::Discord, P::Ui]), default_enabled: false, required: false },
        PluginDescriptor { id: "ShowHiddenThings".into(), name: "ShowHiddenThings".into(), description: "Показывает скрытые системные индикаторы, тайм-ауты и метаданные аккаунтов.".into(), category: C::Interface, permissions: pset(&[P::Discord, P::Ui]), default_enabled: false, required: false },
        PluginDescriptor { id: "MemberCount".into(), name: "MemberCount".into(), description: "Показывает счётчик участников онлайн и всего на сервере.".into(), category: C::Interface, permissions: pset(&[P::Gateway, P::Ui]), default_enabled: true, required: false },
        PluginDescriptor { id: "ReadAllNotificationsButton".into(), name: "ReadAllNotificationsButton".into(), description: "Кнопка «Прочитать всё» для мгновенного сброса непрочитанных пингов.".into(), category: C::Utility, permissions: pset(&[P::Http, P::Ui]), default_enabled: true, required: false },
        PluginDescriptor { id: "PlatformIndicators".into(), name: "PlatformIndicators".into(), description: "Значки устройства (ПК / Web / Телефон) рядом с никами пользователей.".into(), category: C::Interface, permissions: pset(&[P::Gateway, P::Ui]), default_enabled: true, required: false },
        PluginDescriptor { id: "CallTimer".into(), name: "CallTimer".into(), description: "Таймер длительности текущего голосового звонка или канала.".into(), category: C::Utility, permissions: pset(&[P::Gateway, P::Ui]), default_enabled: true, required: false },
        PluginDescriptor { id: "CopyUserURLs".into(), name: "CopyUserURLs".into(), description: "Пункт «Скопировать ссылку на профиль» в контекстном меню пользователя.".into(), category: C::Utility, permissions: pset(&[P::Ui]), default_enabled: true, required: false },
        PluginDescriptor { id: "FixSpotifyEmbeds".into(), name: "FixSpotifyEmbeds".into(), description: "Исправляет отображение и громкость превью треков Spotify.".into(), category: C::Utility, permissions: pset(&[P::Ui, P::Hooks]), default_enabled: false, required: false },
        PluginDescriptor { id: "HideAttachments".into(), name: "HideAttachments".into(), description: "Быстрое скрытие и раскрытие вложений в чате одним кликом.".into(), category: C::Interface, permissions: pset(&[P::Ui]), default_enabled: false, required: false },
        PluginDescriptor { id: "ValidReply".into(), name: "ValidReply".into(), description: "Подгружает пропавшие исходные сообщения в ответах.".into(), category: C::Messages, permissions: pset(&[P::Http, P::Messages]), default_enabled: true, required: false },
    ]
}
