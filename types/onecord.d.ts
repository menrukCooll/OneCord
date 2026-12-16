export type OneCordPermission = "gateway" | "gateway-send" | "discord" | "http" | "messages" | "hooks" | "ui" | "themes" | "commands";
export type OneCordBannerMode = "monochrome" | "oneshot-purple";
export type OneCordLanguage = "ru" | "en";

export interface OneCordAPI {
  readonly version: string;
  readonly language: OneCordLanguage;
  readonly bannerMode: OneCordBannerMode;
  gateway: { on(type: string, cb: (evt: { type: string; payload: Record<string, unknown> }) => boolean | void): () => void; send(op: number, data: unknown): void; };
  on(hook: string, cb: (...args: unknown[]) => unknown): () => void;
  hook(target: string, cb: (...args: unknown[]) => unknown): () => void;
  ui: { toast(msg: string): void; toggleBannerOneShot(): OneCordBannerMode; setLanguage(lang: OneCordLanguage): OneCordLanguage; };
  commands: { register(name: string, desc: string, run: (args: string[]) => string | void): void; };
  messages: { markDeleted(channelId: string, messageId: string): void; appendEditHistory(channelId: string, messageId: string, prev: string): void; };
  settings: { get<T = unknown>(plugin: string, key: string, fallback: T): T; set(plugin: string, key: string, value: unknown): void; };
  storage: { read(key: string): string | null; write(key: string, value: string): void; };
  log: { info(msg: string): void; warn(msg: string): void; error(msg: string): void; };
  stores: Record<string, unknown>;
  discord: Record<string, unknown>;
  fetch(url: string, init?: { method?: string; headers?: Record<string, string>; body?: string }): Promise<{ status: number; text(): Promise<string> }>;
}

declare global { const onecord: OneCordAPI; }
