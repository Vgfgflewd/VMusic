<script lang="ts">
  import { onMount } from "svelte";
  import { Search, KeyRound, Youtube, AlertCircle, LoaderCircle, Play, Pause, SkipBack, SkipForward, Volume2, Heart } from "lucide-svelte";

  declare global {
    interface Window {
      YT?: any;
      onYouTubeIframeAPIReady?: () => void;
    }
  }

  type Video = { id: string; title: string; channel: string; thumbnail: string };
  let apiKey = $state("");
  let showSettings = $state(false);
  let query = $state("");
  let videos = $state<Video[]>([]);
  let selected = $state<Video | null>(null);
  let loading = $state(false);
  let error = $state("");
  let ytReady = $state(false);
  let playerHost: HTMLDivElement;
  let player: any = null;
  let playerReady = $state(false);
  let isPlaying = $state(false);
  let currentTime = $state(0);
  let duration = $state(0);
  let volume = $state(75);
  let liked = $state<string[]>([]);
  let clock: ReturnType<typeof setInterval> | null = null;

  onMount(() => {
    try { apiKey = localStorage.getItem("vmusic.youtube.apiKey") ?? ""; } catch { apiKey = ""; }
    if (window.YT?.Player) { ytReady = true; return; }
    window.onYouTubeIframeAPIReady = () => { ytReady = true; };
    if (!document.querySelector('script[src="https://www.youtube.com/iframe_api"]')) {
      const script = document.createElement("script");
      script.src = "https://www.youtube.com/iframe_api";
      document.head.appendChild(script);
    }
    return () => {
      if (clock) clearInterval(clock);
      try { player?.destroy(); } catch {}
      player = null;
    };
  });

  function saveKey() {
    try {
      localStorage.setItem("vmusic.youtube.apiKey", apiKey.trim());
      apiKey = apiKey.trim();
      showSettings = false;
      error = "";
    } catch { error = "Не удалось сохранить ключ в настройках приложения."; }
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
        throw new Error(data?.error?.message ?? "Ошибка YouTube API: " + response.status);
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
    } finally { loading = false; }
  }

  function createPlayer(videoId: string) {
    if (!window.YT?.Player || !playerHost) return;
    player = new window.YT.Player(playerHost, {
      width: "356",
      height: "200",
      videoId,
      playerVars: { autoplay: 1, controls: 0, rel: 0, playsinline: 1, enablejsapi: 1 },
      events: {
        onReady: (event: any) => {
          playerReady = true;
          event.target.setVolume(volume);
          event.target.playVideo();
          if (clock) clearInterval(clock);
          clock = setInterval(() => {
            if (!player) return;
            currentTime = Math.floor(player.getCurrentTime?.() ?? 0);
            duration = Math.floor(player.getDuration?.() ?? 0);
          }, 500);
        },
        onStateChange: (event: any) => {
          isPlaying = event.data === 1;
          if (event.data === 0) playNext();
          if (event.data === 1) duration = Math.floor(event.target.getDuration?.() ?? 0);
        },
        onError: () => { error = "YouTube не разрешил воспроизведение этого видео. Попробуй другой результат."; isPlaying = false; }
      }
    });
  }

  $effect(() => {
    const videoId = selected?.id;
    if (!videoId || !ytReady || !playerHost) return;
    if (player?.loadVideoById) {
      playerReady = false;
      currentTime = 0;
      duration = 0;
      player.loadVideoById(videoId);
    } else if (!player) createPlayer(videoId);
  });

  function togglePlayback() {
    if (!playerReady || !player) return;
    if (isPlaying) player.pauseVideo(); else player.playVideo();
  }
  function playNext() {
    if (!videos.length || !selected) return;
    const index = videos.findIndex((v) => v.id === selected?.id);
    selected = videos[(index + 1) % videos.length];
  }
  function playPrevious() {
    if (!videos.length || !selected) return;
    if (currentTime > 3) { player?.seekTo(0, true); return; }
    const index = videos.findIndex((v) => v.id === selected?.id);
    selected = videos[(index - 1 + videos.length) % videos.length];
  }
  function seek(value: string) {
    const next = Number(value);
    currentTime = next;
    if (playerReady) player?.seekTo(next, true);
  }
  function setPlayerVolume(value: string) {
    volume = Number(value);
    player?.setVolume(volume);
  }
  function formatTime(value: number) {
    const mins = Math.floor(value / 60);
    const secs = value % 60;
    return mins + ":" + String(secs).padStart(2, "0");
  }
  function toggleLike() {
    if (!selected) return;
    liked = liked.includes(selected.id) ? liked.filter((id) => id !== selected?.id) : [...liked, selected.id];
  }
</script>

<section class="yt-panel">
  <div class="yt-heading">
    <div><div class="yt-eyebrow"><Youtube size={14}/> ОСНОВНОЙ МУЗЫКАЛЬНЫЙ КАТАЛОГ</div><h2>Поиск музыки</h2><p>Ищи музыку на YouTube. Управление воспроизведением — в нижнем плеере VMusic.</p></div>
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
      <div class="yt-player-title"><div><b>Источник воспроизведения YouTube</b><small>{selected.title} · {selected.channel}</small></div><button onclick={() => { player?.stopVideo?.(); selected = null; isPlaying = false; }}>Остановить</button></div>
      <div class="yt-official-player"><div bind:this={playerHost}></div></div>
      <small class="yt-note">Официальный видеоплеер YouTube остаётся видимым. Основное управление находится в нижней панели VMusic.</small>
    </div>
  {/if}

  {#if videos.length}
    <div class="yt-results">{#each videos as video (video.id)}
      <button class:selected={selected?.id === video.id} class="yt-result" onclick={() => { selected = video; isPlaying = true; }}>
        {#if video.thumbnail}<img src={video.thumbnail} alt=""/>{:else}<span class="yt-thumb"><Youtube size={22}/></span>{/if}
        <span class="yt-result-text"><b>{video.title}</b><small>{video.channel}</small></span>
        {#if selected?.id === video.id && isPlaying}<span class="playing-mark">Играет</span>{:else}<Play size={18}/>{/if}
      </button>
    {/each}</div>
  {/if}
</section>

{#if selected}
  <div class="vmusic-dock">
    <div class="dock-track">
      {#if selected.thumbnail}<img class="dock-cover" src={selected.thumbnail} alt=""/>{:else}<div class="dock-cover dock-placeholder"><Youtube size={22}/></div>{/if}
      <div class="dock-meta"><b>{selected.title}</b><small>{selected.channel}</small></div>
      <button class:liked={liked.includes(selected.id)} class="dock-like" aria-label="В избранное" title="В избранное" onclick={toggleLike}><Heart size={17}/></button>
    </div>
    <div class="dock-center">
      <div class="dock-controls">
        <button aria-label="Предыдущий трек" title="Предыдущий" onclick={playPrevious}><SkipBack size={18}/></button>
        <button class="dock-play" aria-label={isPlaying ? "Пауза" : "Продолжить"} title={isPlaying ? "Пауза" : "Продолжить"} onclick={togglePlayback}>{#if isPlaying}<Pause size={19}/>{:else}<Play size={19}/>{/if}</button>
        <button aria-label="Следующий трек" title="Следующий" onclick={playNext}><SkipForward size={18}/></button>
      </div>
      <div class="dock-progress"><span>{formatTime(currentTime)}</span><input aria-label="Перемотка" type="range" min="0" max={Math.max(duration, 1)} value={Math.min(currentTime, Math.max(duration, 1))} oninput={(e) => seek(e.currentTarget.value)}/><span>{duration ? formatTime(duration) : "--:--"}</span></div>
    </div>
    <div class="dock-volume"><Volume2 size={17}/><input aria-label="Громкость" type="range" min="0" max="100" value={volume} oninput={(e) => setPlayerVolume(e.currentTarget.value)}/></div>
  </div>
{/if}

<style>
  .yt-panel{margin-top:34px;padding-top:25px;border-top:1px solid #252c40;color:#f4f1fa;padding-bottom:24px}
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
  .yt-result{display:flex;align-items:center;gap:12px;text-align:left;padding:8px;border:1px solid #252c40;border-radius:9px;background:#111725;color:#aeb5cc;width:100%}
  .yt-result:hover,.yt-result.selected{border-color:#7463bd;background:#171d30}
  .yt-result img,.yt-thumb{width:88px;height:50px;object-fit:cover;border-radius:6px;flex:none}.yt-thumb{display:grid;place-items:center;background:#292039;color:#bba2ff}
  .yt-result-text{display:grid;gap:5px;flex:1;min-width:0}.yt-result-text b{font-size:11px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}.yt-result-text small{font-size:10px;color:#858ca2}
  .playing-mark{font-size:10px;color:#bda8ff}
  .yt-player-wrap{margin-top:15px;padding:13px;background:#111725;border:1px solid #30364b;border-radius:11px}
  .yt-player-title{display:flex;justify-content:space-between;gap:12px;align-items:center;margin-bottom:10px}.yt-player-title b{display:block;font-size:11px}.yt-player-title small{display:block;margin-top:4px;color:#9295a8;font-size:10px}.yt-player-title button{border:1px solid #343b52;border-radius:7px;background:#171d2d;color:#c5c6d5;padding:7px 10px;font-size:10px}
  .yt-official-player{width:356px;max-width:100%;height:200px;background:#050505;border-radius:8px;overflow:hidden}.yt-official-player>div{width:356px;height:200px;max-width:100%}
  .yt-note{display:block;margin-top:8px;color:#858ca2;font-size:10px}
  .vmusic-dock{position:fixed;z-index:25;left:0;right:0;bottom:0;height:92px;background:#101522;border-top:1px solid #293047;display:grid;grid-template-columns:minmax(0,1fr) minmax(260px,1.2fr) minmax(130px,1fr);align-items:center;padding:0 24px;gap:22px;color:#f5f3fa}
  .dock-track{display:flex;align-items:center;gap:11px;min-width:0}
  .dock-cover{width:54px;height:54px;flex:none;object-fit:cover;border-radius:8px;background:#252034}
  .dock-placeholder{display:grid;place-items:center;color:#bba2ff}
  .dock-meta{display:grid;gap:5px;min-width:0}.dock-meta b{font-size:11px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}.dock-meta small{font-size:10px;color:#8e899b}
  .dock-like{border:0;background:transparent;color:#777184;padding:6px}.dock-like.liked{color:#e77da9}
  .dock-center{width:100%;max-width:430px;justify-self:center}
  .dock-controls{display:flex;justify-content:center;align-items:center;gap:20px;margin-bottom:7px}
  .dock-controls button{border:0;background:transparent;color:#b5b1c2;display:grid;place-items:center;padding:3px}
  .dock-controls .dock-play{width:34px;height:34px;border-radius:50%;background:linear-gradient(135deg,#b18aff,#68a7ff);color:#101522}
  .dock-progress{display:flex;align-items:center;gap:9px;color:#817b8d;font-size:9px}
  .dock-progress input,.dock-volume input{min-width:0;accent-color:#9b83f5;cursor:pointer}
  .dock-progress input{flex:1;height:4px}
  .dock-volume{justify-self:end;display:flex;align-items:center;gap:10px;color:#938da0}.dock-volume input{width:95px}
  .spin{animation:spin 1s linear infinite}@keyframes spin{to{transform:rotate(360deg)}}
  @media(max-width:850px){.vmusic-dock{grid-template-columns:minmax(0,1fr) minmax(220px,1fr);gap:10px;padding:0 12px}.dock-volume{display:none}.dock-cover{width:44px;height:44px}}
</style>
