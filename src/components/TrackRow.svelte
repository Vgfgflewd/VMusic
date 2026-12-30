<script lang="ts">
  import { Play, Music2, Heart } from "lucide-svelte";
  import { artworkUrl, durationLabel, type Track } from "../lib/audius";

  let { track, current, playing, favorites, play, toggleFavorite }: {
    track: Track;
    current: Track | null;
    playing: boolean;
    favorites: string[];
    play: (track: Track) => void;
    toggleFavorite: (track: Track) => void;
  } = $props();

  const fmt = (t: Track) => durationLabel(t.duration);
</script>

<div class="track-row">
  <button class="track-cover" onclick={() => play(track)} aria-label="Воспроизвести">
    {#if artworkUrl(track)}<img src={artworkUrl(track)} alt=""/>{:else}<Music2 size={20}/>{/if}
    <span class="cover-overlay"><Play size={17} fill="currentColor"/></span>
  </button>
  <button class="track-info" onclick={() => play(track)}>
    <b>{track.title}</b>
    <small>{track.user?.name ?? track.user?.handle ?? "Неизвестный исполнитель"}</small>
  </button>
  <span class="track-source">Audius</span>
  <button class="like-btn" class:liked={favorites.includes(track.id)} onclick={() => toggleFavorite(track)} aria-label="Добавить в избранное">
    <Heart size={17} fill={favorites.includes(track.id) ? "currentColor" : "none"}/>
  </button>
  <span class="track-duration">{fmt(track)}</span>
</div>