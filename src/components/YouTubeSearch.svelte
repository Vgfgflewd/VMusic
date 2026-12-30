<script lang="ts">
  import { onMount } from "svelte";
  import { Search, KeyRound, PlayCircle, Youtube, AlertCircle, LoaderCircle } from "lucide-svelte";

  type Video = {
    id: string;
    title: string;
    channel: string;
    thumbnail: string;
  };

  let apiKey = $state("");
  let showSettings = $state(false);
  let query = $state("");
  let videos = $state<Video[]>([]);
  let selected = $state<Video | null>(null);
  let loading = $state(false);
  let error = $state("");

  onMount(() => {
    try { apiKey = localStorage.getItem("vmusic.youtube.apiKey") ?? ""; }
    catch { apiKey = ""; }
  });

  function saveKey() {
    try {
      localStorage.setItem("vmusic.youtube.apiKey", apiKey.trim());
      apiKey = apiKey.trim();
      showSettings = false;
      error = "";
    } catch {
      error = "Не удалось сохранить ключ в настройках приложения.";
    }
  }

  async function searchYouTube() {
    if (!apiKey.trim()) {
      showSettings = true;
      error = "Сначала добавь ключ YouTube Data API v3 в настройках ниже.";
      return;
    }
    if (!query.trim()) return;
    loading = true;
    error = "";
    videos = [];
    selected = null;
    try {
      const url = new URL("https://www.googleapis.com/youtube/v3/search");
      url.searchParams.set("part", "snippet");
      url.searchParams.set("type", "video");
      url.searchParams.set("videoCategoryId", "10");
      url.searchParams.set("maxResults", "15");
      url.searchParams.set("q", query.trim());
      url.searchParams.set("key", apiKey.trim());
      const response = await fetch(url);
      const data = await response.json();
      if (!response.ok) {
        const reason = data?.error?.errors?.[0]?.reason;
        if (reason === "quotaExceeded") throw new Error("Исчерпан дневной лимит YouTube API. Попробуй завтра.");
        if (reason === "keyInvalid") throw new Error("Google отклонил API-ключ. Проверь его в настройках.");
        throw new Error(data?.error?.message ?? `Ошибка YouTube API: ${response.status}`);
      }
      videos = (data.items ?? []).map((item: any) => ({
        id: item.id?.videoId,
        title: item.snippet?.title ?? "Без названия",
        channel: item.snippet?.channelTitle ?? "YouTube",
        thumbnail: item.snippet?.thumbnails?.medium?.url ?? item.snippet?.thumbnails?.default?.url ?? ""
      })).filter((item: Video) => !!item.id);
      if (!videos.length) error = "YouTube ничего не нашёл по этому запросу.";
    } catch (e) {
      error = e instanceof Error ? e.message : "Не удалось выполнить поиск YouTube.";
    } finally {
      loading = false;
    }
  }
</script>

<section class="yt-panel">
  <div class="yt-heading">
    <div><div class="yt-eyebrow"><Youtube size={14}/> ОСНОВНОЙ МУЗЫКАЛЬНЫЙ КАТАЛОГ</div><h2>Поиск музыки</h2><p>Ищи музыку и включай её прямо внутри VMusic с помощью встроенного плеера YouTube.</p></div>
    <button class="yt-settings" onclick={() => showSettings = !showSettings}><KeyRound size={15}/> API-ключ</button>
  </div>

  {#if showSettings}
    <div class="yt-key-box">
      <label for="yt-api-key">YouTube Data API v3</label>
      <div class="yt-key-row"><input id="yt-api-key" type="password" bind:value={apiKey} placeholder="Вставь Google API key"/><button onclick={saveKey}>Сохранить</button></div>
      <small>Ключ сохраняется локально в настройках этого приложения и не добавляется в репозиторий.</small>
    </div>
  {/if}

  <form class="yt-search" onsubmit={(e) => { e.preventDefault(); searchYouTube(); }}>
    <Search size={18}/><input bind:value={query} placeholder="Например, CUPSIZE или madk1d" aria-label="Поиск на YouTube"/>
    <button disabled={loading || !query.trim()}>{#if loading}<LoaderCircle class="spin" size={16}/>{:else}Найти{/if}</button>
  </form>

  {#if error}<div class="yt-error"><AlertCircle size={16}/>{error}</div>{/if}

  {#if selected}
    <div class="yt-player-wrap">
      <div class="yt-player-title"><b>{selected.title}</b><button onclick={() => selected = null}>Закрыть плеер</button></div>
      <iframe title={selected.title} src={"https://www.youtube-nocookie.com/embed/" + selected.id + "?autoplay=1&rel=0"} allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share" referrerpolicy="strict-origin-when-cross-origin" allowfullscreen></iframe>
      <small>Воспроизведение выполняется официальным плеером YouTube.</small>
    </div>
  {/if}

  {#if videos.length}
    <div class="yt-results">{#each videos as video (video.id)}
      <button class:selected={selected?.id === video.id} class="yt-result" onclick={() => selected = video}>
        {#if video.thumbnail}<img src={video.thumbnail} alt=""/>{:else}<span class="yt-thumb"><Youtube size={22}/></span>{/if}
        <span class="yt-result-text"><b>{video.title}</b><small>{video.channel}</small></span><PlayCircle size={19}/>
      </button>
    {/each}</div>
  {/if}
</section>

<style>
  .yt-panel{margin-top:34px;padding-top:25px;border-top:1px solid #252c40;color:#f4f1fa}
  .yt-heading{display:flex;align-items:flex-start;justify-content:space-between;gap:15px;margin-bottom:16px}
  .yt-eyebrow{display:flex;align-items:center;gap:7px;color:#a8a2bd;font-size:10px;font-weight:800;letter-spacing:1.2px}
  h2{font-size:19px;margin:8px 0 5px;letter-spacing:-.5px}
  p{font-size:11px;color:#9295a8;margin:0}
  .yt-settings,.yt-key-row button{display:flex;align-items:center;gap:7px;border:1px solid #343b52;border-radius:9px;padding:9px 12px;background:#171d2d;color:#d4d7e7;font-size:11px}
  .yt-key-box{padding:14px;background:#121725;border:1px solid #30364b;border-radius:11px;margin-bottom:14px}
  label{display:block;color:#b8b8c9;font-size:11px;margin-bottom:8px}
  .yt-key-row{display:flex;gap:8px}.yt-key-row input,.yt-search input{min-width:0;flex:1;background:transparent;border:0;outline:0;color:white;font:inherit;font-size:12px}
  .yt-key-row input{padding:10px;background:#0c111d;border:1px solid #30364b;border-radius:8px}
  .yt-key-box small{display:block;margin-top:8px;color:#82889d;font-size:10px}
  .yt-search{height:48px;display:flex;align-items:center;gap:10px;padding:0 9px 0 14px;background:#121725;border:1px solid #30364b;border-radius:10px;color:#9295a8}
  .yt-search:focus-within{border-color:#8b7af2}.yt-search button{border:0;border-radius:8px;background:linear-gradient(110deg,#9257e9,#557ce8);color:white;padding:9px 14px;font-size:11px;font-weight:700}
  .yt-search button:disabled{opacity:.5}.yt-error{display:flex;align-items:center;gap:8px;padding:11px;margin-top:12px;border:1px solid #75445b;border-radius:9px;background:#291b2a;color:#f2a4b5;font-size:11px}
  .yt-results{display:grid;gap:7px;margin-top:15px}
  .yt-result{display:flex;align-items:center;gap:12px;text-align:left;padding:8px;border:1px solid #252c40;border-radius:9px;background:#111725;color:#aeb5cc}
  .yt-result:hover,.yt-result.selected{border-color:#7463bd;background:#171d30}
  .yt-result img,.yt-thumb{width:88px;height:50px;object-fit:cover;border-radius:6px;flex:none}.yt-thumb{display:grid;place-items:center;background:#292039;color:#bba2ff}
  .yt-result-text{display:grid;gap:5px;flex:1;min-width:0}.yt-result-text b{font-size:11px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}.yt-result-text small{font-size:10px;color:#858ca2}
  .yt-player-wrap{margin-top:15px;padding:12px;background:#111725;border:1px solid #30364b;border-radius:11px}
  .yt-player-title{display:flex;justify-content:space-between;gap:12px;align-items:center;margin-bottom:10px}.yt-player-title b{font-size:11px}.yt-player-title button{border:0;background:transparent;color:#a9a2c2;font-size:10px}
  iframe{display:block;width:min(100%,560px);aspect-ratio:16/9;border:0;border-radius:8px;background:#050505}.yt-player-wrap>small{display:block;margin-top:8px;color:#858ca2;font-size:10px}
  .spin{animation:spin 1s linear infinite}@keyframes spin{to{transform:rotate(360deg)}}
</style>
