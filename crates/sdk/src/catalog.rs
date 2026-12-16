use crate::i18n::AppLanguage;
use crate::permissions::PluginPermission as P;
use crate::plugin::{PluginCategory as C, PluginDescriptor};
use std::collections::BTreeSet;

fn pset(items: &[P]) -> BTreeSet<P> {
    items.iter().copied().collect()
}

pub fn builtin_plugins() -> Vec<PluginDescriptor> {
    builtin_plugins_for(AppLanguage::Ru)
}

pub fn builtin_plugins_for(lang: AppLanguage) -> Vec<PluginDescriptor> {
    let ru = lang == AppLanguage::Ru;
    vec![
        PluginDescriptor {
            id: "Settings".into(),
            name: "Settings".into(),
            description: if ru {
                "Интегрирует секцию ONECORD в нативные настройки Discord Phoenix без изменения темы Discord."
            } else {
                "Integrates the ONECORD section into native Discord Phoenix settings without altering Discord's theme."
            }.into(),
            category: C::Core,
            permissions: pset(&[P::Ui]),
            default_enabled: true,
            required: true,
        },
        PluginDescriptor {
            id: "CrashHandler".into(),
            name: "CrashHandler".into(),
            description: if ru {
                "Защита от падений (fail-safe): безопасно отключает несовместимый хук при обновлении Phoenix."
            } else {
                "Fail-safe crash protection: safely disables incompatible hooks after Phoenix updates."
            }.into(),
            category: C::Core,
            permissions: pset(&[P::Hooks]),
            default_enabled: true,
            required: true,
        },
        PluginDescriptor {
            id: "NoTrack".into(),
            name: "NoTrack".into(),
            description: if ru {
                "Защита приватности как в Vencord: полностью режет телеметрию Discord (science, metrics, Sentry, crash reports)."
            } else {
                "Vencord-style privacy protection: blocks Discord telemetry (science, metrics, Sentry, crash reports)."
            }.into(),
            category: C::Privacy,
            permissions: pset(&[P::Http, P::Hooks]),
            default_enabled: true,
            required: true,
        },
        PluginDescriptor {
            id: "MessageLogger".into(),
            name: "MessageLogger".into(),
            description: if ru {
                "Сохраняет удалённые и отредактированные сообщения строго локально с лимитом ОЗУ."
            } else {
                "Keeps deleted and edited messages strictly locally with a bounded RAM cache."
            }.into(),
            category: C::Messages,
            permissions: pset(&[P::Gateway, P::Messages, P::Ui]),
            default_enabled: true,
            required: false,
        },
        PluginDescriptor {
            id: "FakeNitro".into(),
            name: "FakeNitro".into(),
            description: if ru {
                "Безопасный режим как в Vencord: отправляет кастомные эмодзи и стикеры обычными ссылками без подмены пакетов Nitro."
            } else {
                "Safe Vencord-style mode: sends custom emojis and stickers as plain CDN links without forging Nitro payloads."
            }.into(),
            category: C::Nitro,
            permissions: pset(&[P::Messages, P::Ui, P::Hooks]),
            default_enabled: true,
            required: false,
        },
        PluginDescriptor {
            id: "ClearURLs".into(),
            name: "ClearURLs".into(),
            description: if ru {
                "Автоматически вырезает UTM, fbclid, si и прочие трекеры из ссылок перед отправкой."
            } else {
                "Automatically strips UTM, fbclid, si, and other tracking query parameters from links."
            }.into(),
            category: C::Privacy,
            permissions: pset(&[P::Messages, P::Hooks]),
            default_enabled: true,
            required: false,
        },
        PluginDescriptor {
            id: "SilentTyping".into(),
            name: "SilentTyping".into(),
            description: if ru {
                "Скрывает статус «печатает...» от других пользователей в каналах и ЛС."
            } else {
                "Hides the typing indicator from other users in channels and DMs."
            }.into(),
            category: C::Privacy,
            permissions: pset(&[P::Http, P::Hooks]),
            default_enabled: false,
            required: false,
        },
        PluginDescriptor {
            id: "NoReplyMention".into(),
            name: "NoReplyMention".into(),
            description: if ru {
                "По умолчанию отключает упоминание (пинг) при ответе на сообщение."
            } else {
                "Disables reply pings by default when replying to messages."
            }.into(),
            category: C::Messages,
            permissions: pset(&[P::Messages, P::Hooks]),
            default_enabled: false,
            required: false,
        },
        PluginDescriptor {
            id: "SendTimestamps".into(),
            name: "SendTimestamps".into(),
            description: if ru {
                "Вставка локальных меток времени Discord (<t:unix:R>) через команду /timestamp."
            } else {
                "Insert local Discord timestamps (<t:unix:R>) via the /timestamp command."
            }.into(),
            category: C::Messages,
            permissions: pset(&[P::Commands, P::Messages]),
            default_enabled: true,
            required: false,
        },
        PluginDescriptor {
            id: "ViewRaw".into(),
            name: "ViewRaw".into(),
            description: if ru {
                "Просмотр исходного JSON и сырого Markdown любого сообщения локально."
            } else {
                "Inspect the raw JSON and Markdown source of any message locally."
            }.into(),
            category: C::Utility,
            permissions: pset(&[P::Commands, P::Messages, P::Ui]),
            default_enabled: true,
            required: false,
        },
        PluginDescriptor {
            id: "ShowHiddenChannels".into(),
            name: "ShowHiddenChannels".into(),
            description: if ru {
                "Локально отображает скрытые каналы из уже полученного кэша сервера без запросов к API."
            } else {
                "Locally displays hidden channels from existing guild cache without extra API calls."
            }.into(),
            category: C::Interface,
            permissions: pset(&[P::Discord, P::Ui]),
            default_enabled: false,
            required: false,
        },
        PluginDescriptor {
            id: "ShowHiddenThings".into(),
            name: "ShowHiddenThings".into(),
            description: if ru {
                "Показывает локально доступные системные индикаторы, тайм-ауты и метаданные аккаунтов."
            } else {
                "Shows locally available system indicators, timeouts, and account metadata."
            }.into(),
            category: C::Interface,
            permissions: pset(&[P::Discord, P::Ui]),
            default_enabled: false,
            required: false,
        },
        PluginDescriptor {
            id: "MemberCount".into(),
            name: "MemberCount".into(),
            description: if ru {
                "Показывает счётчик участников онлайн и всего на сервере из кэша Gateway."
            } else {
                "Displays online and total member counts from the Gateway cache."
            }.into(),
            category: C::Interface,
            permissions: pset(&[P::Gateway, P::Ui]),
            default_enabled: true,
            required: false,
        },
        PluginDescriptor {
            id: "ReadAllNotificationsButton".into(),
            name: "ReadAllNotificationsButton".into(),
            description: if ru {
                "Кнопка «Прочитать всё» с мягким лимитом запросов (без спама в API)."
            } else {
                "Adds a rate-limited 'Read All' button to clear unread notifications safely."
            }.into(),
            category: C::Utility,
            permissions: pset(&[P::Http, P::Ui]),
            default_enabled: true,
            required: false,
        },
        PluginDescriptor {
            id: "PlatformIndicators".into(),
            name: "PlatformIndicators".into(),
            description: if ru {
                "Значки устройства (ПК / Web / Телефон) рядом с никами пользователей."
            } else {
                "Shows platform icons (Desktop / Web / Mobile) next to usernames."
            }.into(),
            category: C::Interface,
            permissions: pset(&[P::Gateway, P::Ui]),
            default_enabled: true,
            required: false,
        },
        PluginDescriptor {
            id: "CallTimer".into(),
            name: "CallTimer".into(),
            description: if ru {
                "Локальный таймер длительности текущего голосового звонка или канала."
            } else {
                "Local elapsed timer for the active voice call or channel."
            }.into(),
            category: C::Utility,
            permissions: pset(&[P::Gateway, P::Ui]),
            default_enabled: true,
            required: false,
        },
        PluginDescriptor {
            id: "CopyUserURLs".into(),
            name: "CopyUserURLs".into(),
            description: if ru {
                "Пункт «Скопировать ссылку на профиль» в контекстном меню пользователя."
            } else {
                "Adds 'Copy Profile URL' to user context menus."
            }.into(),
            category: C::Utility,
            permissions: pset(&[P::Ui]),
            default_enabled: true,
            required: false,
        },
        PluginDescriptor {
            id: "FixSpotifyEmbeds".into(),
            name: "FixSpotifyEmbeds".into(),
            description: if ru {
                "Исправляет отображение и громкость превью треков Spotify."
            } else {
                "Fixes Spotify embed playback and preview volume."
            }.into(),
            category: C::Utility,
            permissions: pset(&[P::Ui, P::Hooks]),
            default_enabled: false,
            required: false,
        },
        PluginDescriptor {
            id: "HideAttachments".into(),
            name: "HideAttachments".into(),
            description: if ru {
                "Быстрое локальное скрытие и раскрытие вложений в чате одним кликом."
            } else {
                "Toggle visibility of chat attachments locally with one click."
            }.into(),
            category: C::Interface,
            permissions: pset(&[P::Ui]),
            default_enabled: false,
            required: false,
        },
        PluginDescriptor {
            id: "ValidReply".into(),
            name: "ValidReply".into(),
            description: if ru {
                "Подгружает пропавшие исходные сообщения в ответах по клику (с лимитом запросов)."
            } else {
                "Fetches missing referenced reply messages on click with rate limiting."
            }.into(),
            category: C::Messages,
            permissions: pset(&[P::Http, P::Messages]),
            default_enabled: true,
            required: false,
        },
    ]
}
