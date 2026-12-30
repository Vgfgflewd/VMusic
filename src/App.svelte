<script lang="ts">
  import { Headphones, Search, House, Library, Heart, ListMusic, Settings, Music2, Radio, Minus, Square, X, Youtube } from "lucide-svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import YouTubeSearch from "./components/YouTubeSearch.svelte";

  let activeTab = $state("Главная");
  const appWindow = getCurrentWindow();

  function beginWindowDrag(event: PointerEvent) {
    if (event.button !== 0) return;
    const target = event.target as HTMLElement;
    if (target.closest("button")) return;
    void appWindow.startDragging();
  }
  async function minimizeWindow() { await appWindow.minimize(); }
  async function toggleMaximizeWindow() { await appWindow.toggleMaximize(); }
  async function closeWindow() { await appWindow.close(); }
  function selectTab(tab: string) { activeTab = tab; }
</script>

<svelte:head><title>VMusic — твоя музыка</title><meta name="description" content="VMusic — музыкальный плеер на базе YouTube" /></svelte:head>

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
      <button class:active={activeTab === "Моя коллекция"} onclick={() => selectTab("Моя коллекция")}><Library size={18}/>Моя коллекция</button>
    </nav>
    <div class="nav-label collection-label">ТВОЯ МУЗЫКА</div>
    <nav>
      <button class:active={activeTab === "Любимые треки"} onclick={() => selectTab("Любимые треки")}><Heart size={18}/>Любимые треки</button>
      <button class:active={activeTab === "Плейлисты"} onclick={() => selectTab("Плейлисты")}><ListMusic size={18}/>Плейлисты</button>
    </nav>
    <div class="sidebar-bottom"><div class="api-status"><span class="status-dot"></span><span>YouTube Music</span></div><div class="version">VMusic · Версия 0.2.0</div></div>
  </aside>

  <main class="main">
    <header class="topbar">
      <div class="breadcrumb">VMusic <span>/</span> {activeTab}</div>
      <div class="top-actions"><span class="open-label"><Youtube size={15}/> YouTube Music</span><button class="settings" title="Настройки YouTube" onclick={() => selectTab("Настройки")}><Settings size={19}/></button></div>
    </header>

    <section class="content">
      {#if activeTab === "Главная"}
        <div class="hero">
          <div class="hero-copy"><div class="eyebrow"><span class="eyebrow-line"></span> ТВОЯ МУЗЫКА — ТВОИ ПРАВИЛА</div><h1>Слушай то,<br/>что <span>любишь.</span></h1><p>Ищи любимых исполнителей, находи новые композиции и включай музыку прямо внутри VMusic.</p><button class="primary-btn" onclick={() => selectTab("Поиск")}><Search size={17}/> Найти музыку</button></div>
          <div class="hero-art"><div class="orb orb-one"></div><div class="orb orb-two"></div><div class="vinyl"><div class="vinyl-center"><Headphones size={38}/></div></div><div class="floating-note">♫</div></div>
        </div>
        <div class="section-heading"><div><div class="eyebrow muted">ЕДИНЫЙ МУЗЫКАЛЬНЫЙ ИСТОЧНИК</div><h2>YouTube Music внутри VMusic</h2></div></div>
        <div class="quick-grid">
          <button class="quick-card" onclick={() => selectTab("Поиск")}><div class="quick-icon purple"><Search size={22}/></div><div><b>Найти треки</b><small>Поиск по YouTube</small></div><span class="card-arrow">↗</span></button>
          <button class="quick-card" onclick={() => selectTab("Любимые треки")}><div class="quick-icon pink"><Heart size={22}/></div><div><b>Избранное</b><small>Твои любимые композиции</small></div><span class="card-arrow">↗</span></button>
          <button class="quick-card" onclick={() => selectTab("Моя коллекция")}><div class="quick-icon blue"><Library size={22}/></div><div><b>Моя коллекция</b><small>Твоя музыкальная библиотека</small></div><span class="card-arrow">↗</span></button>
        </div>
      {:else if activeTab === "Поиск"}
        <div class="search-hero">
          <div class="search-hero-glow"></div>
          <div class="search-hero-copy">
            <div class="eyebrow"><span class="eyebrow-line"></span> ТВОЯ СЛЕДУЮЩАЯ ЛЮБИМАЯ ПЕСНЯ</div>
            <h1>Найди свой<br/><span>звук.</span></h1>
            <p>Ищи исполнителей, альбомы и музыкальные видео в каталоге YouTube.</p>
          </div>
          <div class="search-hero-art"><div class="search-disc"><div class="search-disc-core"><Music2 size={34}/></div></div><span class="search-spark spark-a">✦</span><span class="search-spark spark-b">♫</span></div>
        </div>
        <div class="search-workspace">
          <div class="search-section-kicker">ЕДИНЫЙ ИСТОЧНИК МУЗЫКИ</div>
          <p style="color:var(--muted);margin:8px 0 0">Поиск и воспроизведение YouTube находятся прямо в VMusic.</p>
        </div>
        <YouTubeSearch />
      {:else if activeTab === "Настройки"}
        <div class="page-title"><div class="eyebrow muted">ПОДКЛЮЧЕНИЕ</div><h1>Настройки</h1><p>Настрой доступ к поиску YouTube.</p></div>
        <div class="settings-panel" style="max-width:720px;padding:24px;border:1px solid var(--border);border-radius:18px;background:var(--panel);">
          <h2>YouTube Data API v3</h2>
          <p>API-ключ можно добавить в разделе поиска. Он хранится локально в настройках приложения.</p>
          <button class="primary-btn" onclick={() => selectTab("Поиск")}><Youtube size={16}/> Перейти к поиску и настройке ключа</button>
        </div>
      {:else if activeTab === "Любимые треки" || activeTab === "Моя коллекция" || activeTab === "Плейлисты"}
        <div class="page-title"><div class="eyebrow muted">ТВОЯ МУЗЫКА</div><h1>{activeTab}</h1><p>Раздел будет подключён к общей библиотеке VMusic на следующем этапе.</p></div>
        <div class="empty-state"><div class="empty-icon"><Music2 size={30}/></div><h3>Раздел готовится</h3><p>Сейчас мы сосредоточились на поиске и воспроизведении музыки через YouTube.</p><button class="primary-btn" onclick={() => selectTab("Поиск")}><Search size={17}/> Перейти к поиску</button></div>
      {/if}
    </section>
  </main>
</div>
