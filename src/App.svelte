<script lang="ts">
  import { Headphones, Search, House, Library, Heart, ListMusic, Settings, Play, Pause, SkipBack, SkipForward, Volume2, Music2, Disc3, LoaderCircle, AlertCircle, Radio, Minus, Square, X } from "lucide-svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { invoke } from "@tauri-apps/api/core";
  import { searchTracks, streamUrl, artworkUrl, durationLabel, type Track } from "./lib/audius";
  import TrackRow from "./components/TrackRow.svelte";
  import YouTubeSearch from "./components/YouTubeSearch.svelte";

  let query = $state("");
  let tracks = $state<Track[]>([]);
  let current = $state<Track | null>(null);
  let playing = $state(false);
  let loading = $state(false);
  let error = $state("");
  let audio: HTMLAudioElement;
  let activeTab = $state("Главная");
  let favorites = $state<string[]>([]);
  let recent = $state<Track[]>([]);
  let volume = $state(0.75);
  let queue = $state<Track[]>([]);
  let selectedSources = $state<string[]>(["Audius", "YouTube"]);
  let currentIndex = $state(-1);
  let currentTime = $state(0);
  let totalDuration = $state(0);
  let yandexToken = $state("");
  let yandexTokenSaved = $state(false);
  let yandexStatus = $state("");
  let yandexBusy = $state(false);
  let soundcloudClientId = $state("");
  let soundcloudClientSecret = $state("");
  let soundcloudKeysSaved = $state(false);
  let soundcloudStatus = $state("");
  let soundcloudBusy = $state(false);
  let zvukStatus = $state("");
  const appWindow = getCurrentWindow();

  async function checkYandexToken() {
    try { yandexTokenSaved = await invoke<boolean>("has_yandex_token"); }
    catch { yandexStatus = "Не удалось проверить защищённое хранилище Windows."; }
  }
  async function saveYandexToken() {
    if (!yandexToken.trim()) { yandexStatus = "Вставь токен в поле перед сохранением."; return; }
    yandexBusy = true; yandexStatus = "";
    try {
      await invoke("save_yandex_token", { token: yandexToken.trim() });
      yandexToken = ""; yandexTokenSaved = true;
      yandexStatus = "Токен сохранён в защищённом хранилище Windows.";
    } catch (e) { yandexStatus = e instanceof Error ? e.message : "Не удалось сохранить токен."; }
    finally { yandexBusy = false; }
  }
  async function removeYandexToken() {
    yandexBusy = true; yandexStatus = "";
    try { await invoke("delete_yandex_token"); yandexTokenSaved = false; yandexToken = ""; yandexStatus = "Токен удалён из хранилища Windows."; }
    catch (e) { yandexStatus = e instanceof Error ? e.message : "Не удалось удалить токен."; }
    finally { yandexBusy = false; }
  }
  checkYandexToken();
  async function checkSoundCloudKeys() {
    try { soundcloudKeysSaved = await invoke<boolean>("has_soundcloud_keys"); }
    catch { soundcloudStatus = "Не удалось проверить защищённое хранилище Windows."; }
  }
  async function saveSoundCloudKeys() {
    if (!soundcloudClientId.trim() || !soundcloudClientSecret.trim()) {
      soundcloudStatus = "Заполни оба поля перед сохранением."; return;
    }
    soundcloudBusy = true; soundcloudStatus = "";
    try {
      await invoke("save_soundcloud_keys", {
        clientId: soundcloudClientId.trim(),
        clientSecret: soundcloudClientSecret.trim()
      });
      soundcloudClientId = ""; soundcloudClientSecret = "";
      soundcloudKeysSaved = true;
      soundcloudStatus = "Ключи SoundCloud сохранены в защищённом хранилище Windows.";
    } catch (e) { soundcloudStatus = e instanceof Error ? e.message : "Не удалось сохранить ключи."; }
    finally { soundcloudBusy = false; }
  }
  async function removeSoundCloudKeys() {
    soundcloudBusy = true; soundcloudStatus = "";
    try {
      await invoke("delete_soundcloud_keys");
      soundcloudKeysSaved = false;
      soundcloudClientId = ""; soundcloudClientSecret = "";
      soundcloudStatus = "Ключи SoundCloud удалены.";
    } catch (e) { soundcloudStatus = e instanceof Error ? e.message : "Не удалось удалить ключи."; }
    finally { soundcloudBusy = false; }
  }
  checkSoundCloudKeys();

  function beginWindowDrag(event: PointerEvent) {
    if (event.button !== 0) return;
    const target = event.target as HTMLElement;
    if (target.closest("button")) return;
    void appWindow.startDragging();
  }
  async function openZvuk() {
    activeTab = "Звук";
    zvukStatus = "";
    try { await invoke("open_zvuk_window"); }
    catch (e) { zvukStatus = e instanceof Error ? e.message : "Не удалось открыть официальный сервис Звук."; }
  }
  async function minimizeWindow() { await appWindow.minimize(); }
  async function toggleMaximizeWindow() { await appWindow.toggleMaximize(); }
  async function closeWindow() { await appWindow.close(); }
  function onAudioError() {
    if (!audio?.error) return;
    const messages: Record<number, string> = {
      2: "Проблема с сетью при загрузке аудио.",
      3: "Не удалось декодировать аудиофайл.",
      4: "Audius не предоставил совместимый аудиоформат для этого трека."
    };
    error = messages[audio.error.code] ?? "Ошибка загрузки аудио. Попробуй другой трек.";
    playing = false;
  }

  async function search() {
    if (!query.trim()) return;
    if (!selectedSources.includes("Audius")) { error = "Audius не выбран. Яндекс Музыка и SoundCloud пока не подключены к поисковому API; YouTube ищется в отдельном блоке ниже."; tracks = []; return; }
    loading = true; error = "";
    try { tracks = await searchTracks(query.trim()); queue = tracks; currentIndex = -1; if (!tracks.length) error = "Ничего не найдено. Попробуй другой запрос."; }
    catch (e) { error = e instanceof Error ? e.message : "Не удалось выполнить поиск."; }
    finally { loading = false; }
  }

  async function play(track: Track) {
    try {
      if (current?.id === track.id && audio) {
        if (audio.paused) { await audio.play(); playing = true; } else { audio.pause(); playing = false; }
        return;
      }
      const index = queue.findIndex(t => t.id === track.id);
      if (index >= 0) currentIndex = index; else { queue = [track]; currentIndex = 0; }
      current = track; currentTime = 0; totalDuration = track.duration ?? 0;
      const url = await streamUrl(track.id);
      audio.src = url; audio.volume = volume;
      await audio.play(); playing = true;
      recent = [track, ...recent.filter(t => t.id !== track.id)].slice(0, 20);
    } catch (e) {
      error = e instanceof Error ? e.message : "Не удалось запустить воспроизведение этого трека.";
      playing = false;
    }
  }
  async function playAt(index: number) {
    if (index >= 0 && index < queue.length) await play(queue[index]);
  }
  async function nextTrack() {
    if (!queue.length) return;
    await playAt(currentIndex < 0 ? 0 : (currentIndex + 1) % queue.length);
  }
  async function previousTrack() {
    if (!queue.length) return;
    if (audio && audio.currentTime > 3) { audio.currentTime = 0; currentTime = 0; return; }
    await playAt(currentIndex <= 0 ? queue.length - 1 : currentIndex - 1);
  }
  function onTimeUpdate() { if (audio) currentTime = audio.currentTime; }
  function onLoadedMetadata() { if (audio && Number.isFinite(audio.duration)) totalDuration = audio.duration; }
  function seekTo(value: string) { const n = Number(value); if (audio && Number.isFinite(n)) { audio.currentTime = n; currentTime = n; } }
  function timeLabel(n: number) { return Number.isFinite(n) ? `${Math.floor(n/60)}:${String(Math.floor(n%60)).padStart(2,"0")}` : "0:00"; }

  function toggleFavorite(track: Track) {
    favorites = favorites.includes(track.id) ? favorites.filter(id => id !== track.id) : [...favorites, track.id];
  }
  function toggleCurrent() { if (current) play(current); }
  function onEnded() { nextTrack(); }
  function fmt(t: Track | null) { return durationLabel(t?.duration); }
  function selectTab(tab: string) { activeTab = tab; if (tab === "Главная") query = ""; }
  $effect(() => { if (audio) audio.volume = volume; });
</script>

<svelte:head><title>VMusic — твоя музыка</title><meta name="description" content="VMusic — музыкальный плеер" /></svelte:head>
<audio bind:this={audio} onended={onEnded} ontimeupdate={onTimeUpdate} onloadedmetadata={onLoadedMetadata} onerror={onAudioError}></audio>

<div class="window-bar" data-tauri-drag-region onpointerdown={beginWindowDrag}>
  <div class="window-brand" data-tauri-drag-region><span class="window-brand-mark">V</span><span data-tauri-drag-region>VMusic</span></div>
  <div class="window-controls">
    <button onclick={minimizeWindow} aria-label="Свернуть" title="Свернуть"><Minus size={15}/></button>
    <button onclick={toggleMaximizeWindow} aria-label="Развернуть" title="Развернуть"><Square size={12}/></button>
    <button class="close-window" onclick={closeWindow} aria-label="Закрыть" title="Закрыть"><X size={15}/></button>
  </div>
</div>

<div class="app-shell">
  <aside class="sidebar">
    <div class="brand"><div class="brand-mark"><Headphones size={23}/></div><span>VMusic</span></div>
    <div class="nav-label">МЕНЮ</div>
    <nav>
      <button class:active={activeTab === "Главная"} onclick={() => selectTab("Главная")}><House size={18}/>Главная</button>
      <button class:active={activeTab === "Поиск"} onclick={() => selectTab("Поиск")}><Search size={18}/>Поиск</button>
      <button class:active={activeTab === "Звук"} onclick={openZvuk} title="Открыть официальный сервис Звук в отдельном окне"><Music2 size={18}/>Звук</button>
      <button class:active={activeTab === "Моя коллекция"} onclick={() => selectTab("Моя коллекция")}><Library size={18}/>Моя коллекция</button>
    </nav>
    <div class="nav-label collection-label">ТВОЯ МУЗЫКА</div>
    <nav>
      <button class:active={activeTab === "Любимые треки"} onclick={() => selectTab("Любимые треки")}><Heart size={18}/>Любимые треки</button>
      <button class:active={activeTab === "Плейлисты"} onclick={() => selectTab("Плейлисты")}><ListMusic size={18}/>Плейлисты</button>
    </nav>
    <div class="sidebar-bottom"><div class="api-status"><span class="status-dot"></span><span>Музыкальный каталог</span></div><div class="version">VMusic · Версия 0.1.9</div></div>
  </aside>

  <main class="main">
    <header class="topbar">
      <div class="breadcrumb">VMusic <span>/</span> {activeTab}</div>
      <div class="top-actions"><span class="open-label"><Radio size={15}/> Audius + YouTube + Звук</span><button class="settings" title="Настройки YouTube" onclick={() => selectTab("Настройки")}><Settings size={19}/></button></div>
    </header>

    <section class="content">
      {#if activeTab === "Главная"}
        <div class="hero">
          <div class="hero-copy"><div class="eyebrow"><span class="eyebrow-line"></span> ТВОЯ МУЗЫКА — ТВОИ ПРАВИЛА</div><h1>Слушай то,<br/>что <span>любишь.</span></h1><p>Открывай новые треки, находи любимых исполнителей и собирай свою музыкальную коллекцию.</p><button class="primary-btn" onclick={() => selectTab("Поиск")}><Search size={17}/> Найти музыку</button></div>
          <div class="hero-art"><div class="orb orb-one"></div><div class="orb orb-two"></div><div class="vinyl"><div class="vinyl-center"><Headphones size={38}/></div></div><div class="floating-note">♫</div></div>
        </div>
        <div class="section-heading"><div><div class="eyebrow muted">НАЧНИ ЗДЕСЬ</div><h2>Открой для себя музыку</h2></div></div>
        <div class="quick-grid">
          <button class="quick-card" onclick={() => { selectTab("Поиск"); query = "Russian pop"; }}><div class="quick-icon purple"><Search size={22}/></div><div><b>Найти треки</b><small>Поиск по каталогу</small></div><span class="card-arrow">↗</span></button>
          <button class="quick-card" onclick={() => selectTab("Любимые треки")}><div class="quick-icon pink"><Heart size={22}/></div><div><b>Избранное</b><small>Твои любимые композиции</small></div><span class="card-arrow">↗</span></button>
          <button class="quick-card" onclick={() => selectTab("Моя коллекция")}><div class="quick-icon blue"><Library size={22}/></div><div><b>Моя коллекция</b><small>Недавно прослушанное</small></div><span class="card-arrow">↗</span></button>
        </div>
        {#if recent.length}<div class="section-heading recent-heading"><div><div class="eyebrow muted">ВОЗВРАЩАЙСЯ К ЛЮБИМОМУ</div><h2>Недавно прослушанное</h2></div></div><div class="track-list">{#each recent.slice(0,5) as track}<TrackRow {track} {current} {playing} {favorites} {play} {toggleFavorite}/>{/each}</div>{/if}
      {:else if activeTab === "Поиск"}
        <div class="search-hero">
          <div class="search-hero-glow"></div>
          <div class="search-hero-copy">
            <div class="eyebrow"><span class="eyebrow-line"></span> ТВОЯ СЛЕДУЮЩАЯ ЛЮБИМАЯ ПЕСНЯ</div>
            <h1>Найди свой<br/><span>звук.</span></h1>
            <p>Ищи артистов, треки и новые открытия в подключённых музыкальных источниках.</p>
          </div>
          <div class="search-hero-art"><div class="search-disc"><div class="search-disc-core"><Music2 size={34}/></div></div><span class="search-spark spark-a">✦</span><span class="search-spark spark-b">♫</span></div>
        </div>
        <div class="search-workspace">
          <div class="search-section-kicker">ПОИСК ПО КАТАЛОГУ</div>
          <form class="search-box search-box-large" onsubmit={(e) => { e.preventDefault(); search(); }}>
            <Search size={22}/><input bind:value={query} placeholder="Например, CUPSIZE, Кишлак или название трека..." aria-label="Поиск музыки"/>
            <button disabled={loading || !query.trim()}>{#if loading}<LoaderCircle class="spin" size={17}/>{:else}<Search size={16}/> Найти{/if}</button>
          </form>
          <div class="source-row"><div class="source-caption">ИСТОЧНИКИ</div><div class="source-picker">{#each ["Audius", "YouTube"] as source}<label class:source-active={selectedSources.includes(source)}><input type="checkbox" checked={selectedSources.includes(source)} onchange={(e) => selectedSources = e.currentTarget.checked ? [...selectedSources, source] : selectedSources.filter(x => x !== source)}/><span class="source-check">{#if selectedSources.includes(source)}✓{:else}+{/if}</span>{source}</label>{/each}<button class="source-zvuk" onclick={openZvuk}><Music2 size={13}/> Открыть Звук ↗</button></div></div>
          <div class="search-suggestions"><span>ПОПРОБУЙ НАЙТИ</span>{#each ["CUPSIZE", "Кишлак", "madk1d", "тёмный принц"] as artist}<button onclick={() => { query = artist; search(); }}>{artist}<span>↗</span></button>{/each}</div>
        </div>
        {#if error}<div class="error"><AlertCircle size={18}/>{error}</div>{/if}
        {#if tracks.length}<div class="results-heading"><div><div class="search-section-kicker">ГОТОВО К ПРОСЛУШИВАНИЮ</div><h2>Результаты поиска</h2></div><span>{tracks.length} треков · Audius</span></div><div class="track-list">{#each tracks as track}<TrackRow {track} {current} {playing} {favorites} {play} {toggleFavorite}/>{/each}</div>{:else if !loading && !error}<div class="empty-state search-empty"><div class="empty-icon"><Music2 size={30}/></div><h3>С чего начнём?</h3><p>Введи имя исполнителя или название песни — поиск покажет доступные совпадения.</p></div>{/if}
        <div class="youtube-search-wrap"><div class="search-section-kicker">ВИДЕО И МУЗЫКА</div><YouTubeSearch /></div>
      {:else if activeTab === "Звук"}
        <div class="page-title"><div class="eyebrow muted">ОФИЦИАЛЬНЫЙ МУЗЫКАЛЬНЫЙ СЕРВИС</div><h1>Звук</h1><p>Открывай каталог Звука и слушай музыку через официальный веб-сервис.</p></div>
        <div class="zvuk-launch-card">
          <div class="zvuk-launch-icon"><Music2 size={30}/></div>
          <div class="zvuk-launch-copy"><h2>Звук внутри VMusic</h2><p>Официальный сайт откроется в отдельном окне приложения. Войди в свой аккаунт Звука там, чтобы искать музыку и слушать её с учётом доступных для аккаунта функций.</p>
          <button class="primary-btn" onclick={openZvuk}><Music2 size={16}/> Открыть Звук</button></div>
          <div class="zvuk-note">Важно: воспроизведение выполняется официальным плеером Звука, а не нижней панелью VMusic. Мы не извлекаем аудиопотоки и не используем скрытые методы доступа.</div>
        </div>
        {#if zvukStatus}<div class="error"><AlertCircle size={18}/>{zvukStatus}</div>{/if}
      {:else if activeTab === "Настройки"}
        <div class="page-title"><div class="eyebrow muted">ПОДКЛЮЧЕНИЕ И АККАУНТЫ</div><h1>Настройки</h1><p>Защищённое хранение данных музыкальных сервисов на этом компьютере.</p></div>
        <div class="settings-panel" style="max-width:720px;padding:24px;border:1px solid var(--border);border-radius:18px;background:var(--panel);">
          <h2>Яндекс Музыка</h2>
          <p>Токен будет храниться в системном хранилище учётных данных Windows. Он не попадёт в GitHub, обычные настройки приложения или localStorage.</p>
          <div style="display:flex;gap:10px;align-items:center;margin:16px 0;">
            <span class="status-dot" class:connected={yandexTokenSaved}></span>
            <b>{yandexTokenSaved ? "Токен сохранён на этом компьютере" : "Токен не подключён"}</b>
          </div>
          <label for="yandex-token">Токен Яндекс Музыки</label>
          <input id="yandex-token" type="password" autocomplete="off" spellcheck="false" bind:value={yandexToken} placeholder="Вставь токен локально на своём компьютере" style="width:100%;margin:10px 0;padding:13px;border-radius:10px;background:var(--surface);color:var(--text);border:1px solid var(--border);"/>
          <div style="display:flex;gap:10px;flex-wrap:wrap;">
            <button class="primary-btn" disabled={yandexBusy || !yandexToken.trim()} onclick={saveYandexToken}>{yandexBusy ? "Сохранение..." : "Безопасно сохранить"}</button>
            <button class="settings" disabled={yandexBusy || !yandexTokenSaved} onclick={removeYandexToken}>Удалить сохранённый токен</button>
          </div>
          {#if yandexStatus}<p role="status" style="margin-top:14px;">{yandexStatus}</p>{/if}
          <p style="font-size:12px;opacity:.7;margin-top:18px;">Не передавай токен другим людям и не публикуй его. Сохранение токена пока не подключает поиск или воспроизведение — это отдельный следующий этап интеграции.</p>
        </div>
        <div class="settings-panel" style="max-width:720px;padding:24px;margin-top:18px;border:1px solid var(--border);border-radius:18px;background:var(--panel);">
          <h2>SoundCloud</h2>
          <p>Вставь свои API-учётные данные. Оба значения сохраняются в системном хранилище Windows, а не в GitHub или localStorage.</p>
          <div style="display:flex;gap:10px;align-items:center;margin:16px 0;">
            <span class="status-dot" class:connected={soundcloudKeysSaved}></span>
            <b>{soundcloudKeysSaved ? "Ключи сохранены на этом компьютере" : "Ключи не подключены"}</b>
          </div>
          <label for="soundcloud-client-id">Client ID</label>
          <input id="soundcloud-client-id" type="password" autocomplete="off" spellcheck="false" bind:value={soundcloudClientId} placeholder="SoundCloud Client ID" style="width:100%;margin:10px 0;padding:13px;border-radius:10px;background:var(--surface);color:var(--text);border:1px solid var(--border);"/>
          <label for="soundcloud-client-secret">Client Secret</label>
          <input id="soundcloud-client-secret" type="password" autocomplete="off" spellcheck="false" bind:value={soundcloudClientSecret} placeholder="SoundCloud Client Secret" style="width:100%;margin:10px 0;padding:13px;border-radius:10px;background:var(--surface);color:var(--text);border:1px solid var(--border);"/>
          <div style="display:flex;gap:10px;flex-wrap:wrap;">
            <button class="primary-btn" disabled={soundcloudBusy || !soundcloudClientId.trim() || !soundcloudClientSecret.trim()} onclick={saveSoundCloudKeys}>{soundcloudBusy ? "Сохранение..." : "Безопасно сохранить"}</button>
            <button class="settings" disabled={soundcloudBusy || !soundcloudKeysSaved} onclick={removeSoundCloudKeys}>Удалить сохранённые ключи</button>
          </div>
          {#if soundcloudStatus}<p role="status" style="margin-top:14px;">{soundcloudStatus}</p>{/if}
          <p style="font-size:12px;opacity:.7;margin-top:18px;">Не публикуй эти значения и не отправляй их в чат. Сохранение ключей пока не подключает поиск или воспроизведение SoundCloud; для этого нужна отдельная реализация с поддерживаемой авторизацией и доступом API.</p>
        </div>
      {:else if activeTab === "Любимые треки"}
        <div class="page-title"><div class="eyebrow muted">ТВОЯ КОЛЛЕКЦИЯ</div><h1>Любимые треки</h1><p>Композиции, которые ты отметил сердечком.</p></div>
        {@const favTracks = [...tracks, ...recent].filter((t, i, a) => favorites.includes(t.id) && a.findIndex(x => x.id === t.id) === i)}
        {#if favTracks.length}<div class="track-list">{#each favTracks as track}<TrackRow {track} {current} {playing} {favorites} {play} {toggleFavorite}/>{/each}</div>{:else}<div class="empty-state"><div class="empty-icon"><Heart size={30}/></div><h3>Здесь пока пусто</h3><p>Нажимай на сердечко рядом с треком, чтобы добавить его сюда.</p></div>{/if}
      {:else if activeTab === "Моя коллекция" || activeTab === "Плейлисты"}
        <div class="page-title"><div class="eyebrow muted">ТВОЯ МУЗЫКА</div><h1>{activeTab}</h1><p>Твоя музыкальная библиотека на этом устройстве.</p></div>
        <div class="empty-state"><div class="empty-icon"><Disc3 size={30}/></div><h3>Коллекция начинается здесь</h3><p>Найди музыку и добавляй понравившиеся треки в избранное.</p><button class="primary-btn" onclick={() => selectTab("Поиск")}><Search size={17}/> Перейти к поиску</button></div>
      {/if}
    </section>
  </main>

  <footer class="player">
    <div class="now-playing">
      {#if current}<div class="cover">{#if artworkUrl(current)}<img src={artworkUrl(current)} alt="Обложка"/> {:else}<Music2 size={22}/>{/if}</div><div class="now-meta"><b>{current.title}</b><small>{current.user?.name ?? current.user?.handle ?? "Неизвестный исполнитель"}</small></div><button class="like-btn" class:liked={favorites.includes(current.id)} onclick={() => toggleFavorite(current)} title="В избранное"><Heart size={18} fill={favorites.includes(current.id) ? "currentColor" : "none"}/></button>{:else}<div class="cover placeholder"><Music2 size={22}/></div><div class="now-meta"><b>Ничего не играет</b><small>Выбери свой следующий трек</small></div>{/if}
    </div>
    <div class="player-center"><div class="controls"><button disabled={!current || !queue.length} onclick={previousTrack} title="Предыдущий трек"><SkipBack size={18}/></button><button class="play-btn" disabled={!current} onclick={toggleCurrent}>{#if playing}<Pause size={19} fill="currentColor"/>{:else}<Play size={19} fill="currentColor"/>{/if}</button><button disabled={!current || !queue.length} onclick={nextTrack} title="Следующий трек"><SkipForward size={18}/></button></div><div class="progress"><span>{timeLabel(currentTime)}</span><input class="seek-slider" type="range" min="0" max={Math.max(totalDuration,0.1)} step="0.1" value={Math.min(currentTime,totalDuration || 0)} disabled={!current || !totalDuration} oninput={(e) => seekTo(e.currentTarget.value)} aria-label="Перемотка трека"/><span>{timeLabel(totalDuration)}</span></div></div>
    <div class="player-volume"><Volume2 size={18}/><input type="range" min="0" max="1" step="0.01" bind:value={volume} aria-label="Громкость"/></div>
  </footer>
</div>

