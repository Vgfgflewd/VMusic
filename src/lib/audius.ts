// Audius public REST API. Read-only catalog endpoints are available without listener registration.
const API_BASE = "https://api.audius.co/v1";
const APP_NAME = "vmusic_desktop";

export type Track = {
  id: string;
  title: string;
  duration?: number;
  artwork?: { "150x150"?: string; "480x480"?: string; "1000x1000"?: string };
  user?: { name?: string; handle?: string };
  permalink?: string;
};

export async function searchTracks(query: string): Promise<Track[]> {
  const url = new URL(`${API_BASE}/tracks/search`);
  url.searchParams.set("query", query);
  url.searchParams.set("app_name", APP_NAME);
  url.searchParams.set("limit", "25");

  const response = await fetch(url);
  if (!response.ok) {
    throw new Error(`Ошибка поиска Audius: ${response.status}`);
  }

  const json = await response.json();
  if (!Array.isArray(json.data)) {
    throw new Error("Audius вернул ответ в неожиданном формате");
  }
  return json.data;
}

export async function streamUrl(trackId: string): Promise<string> {
  const url = new URL(`${API_BASE}/tracks/${encodeURIComponent(trackId)}/stream`);
  url.searchParams.set("app_name", APP_NAME);
  // Ask Audius for the final media URL instead of relying on the WebView
  // to follow the API's 302 redirect when assigning HTMLAudioElement.src.
  url.searchParams.set("no_redirect", "true");

  const response = await fetch(url);
  if (!response.ok) {
    throw new Error(`Audius не смог подготовить аудиопоток: ${response.status}`);
  }

  const json = await response.json();
  if (typeof json.data !== "string" || !json.data.startsWith("http")) {
    throw new Error("Audius не вернул прямую ссылку на аудио");
  }
  return json.data;
}

export function artworkUrl(track: Track): string {
  return track.artwork?.["480x480"] ?? track.artwork?.["150x150"] ?? "";
}

export function durationLabel(seconds?: number): string {
  if (!seconds || !Number.isFinite(seconds)) return "—:—";
  return `${Math.floor(seconds / 60)}:${String(Math.floor(seconds % 60)).padStart(2, "0")}`;
}
