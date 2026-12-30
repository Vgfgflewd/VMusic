// Audius public discovery API. Hosts are discovered dynamically; no listener account is needed.
const DISCOVERY = "https://api.audius.co";
const APP_NAME = "vmusic_desktop";

export type Track = {
  id: string;
  title: string;
  duration?: number;
  artwork?: { "150x150"?: string; "480x480"?: string; "1000x1000"?: string };
  user?: { name?: string; handle?: string };
  permalink?: string;
};

let apiHost: string | null = null;

async function host(): Promise<string> {
  if (apiHost) return apiHost;
  const response = await fetch(`${DISCOVERY}/`);
  if (!response.ok) throw new Error("Не удалось найти музыкальный сервер Audius");
  const data = await response.json();
  const hosts: string[] = data.data?.map((x: { api: string }) => x.api) ?? [];
  if (!hosts.length) throw new Error("Audius не вернул доступные серверы");
  apiHost = hosts[0].replace(/\/$/, "");
  return apiHost;
}

export async function searchTracks(query: string): Promise<Track[]> {
  const base = await host();
  const url = new URL(`${base}/v1/tracks/search`);
  url.searchParams.set("query", query);
  url.searchParams.set("app_name", APP_NAME);
  url.searchParams.set("limit", "25");
  const response = await fetch(url);
  if (!response.ok) throw new Error(`Ошибка поиска: ${response.status}`);
  const json = await response.json();
  return json.data ?? [];
}

export async function streamUrl(trackId: string): Promise<string> {
  const base = await host();
  return `${base}/v1/tracks/${encodeURIComponent(trackId)}/stream?app_name=${APP_NAME}`;
}

export function artworkUrl(track: Track): string {
  return track.artwork?.["480x480"] ?? track.artwork?.["150x150"] ?? "";
}

export function durationLabel(seconds?: number): string {
  if (!seconds || !Number.isFinite(seconds)) return "—:—";
  return `${Math.floor(seconds / 60)}:${String(Math.floor(seconds % 60)).padStart(2, "0")}`;
}