<script lang="ts">
  import { invoke } from '@tauri-apps/api/tauri';
  import { listen } from '@tauri-apps/api/event';
  import { Download, Check, Bot, Loader2, Trash2 } from 'lucide-svelte';
  import { onMount, onDestroy } from 'svelte';
  
  let status: any = null;
  let catalog: any[] = [];
  let downloading: { [k: string]: number } = {};
  let unlisten: any;
  
  onMount(async () => {
    await refresh();
    unlisten = await listen('download-progress', (e: any) => {
      downloading[e.payload.model] = e.payload.percent;
    });
  });
  
  onDestroy(() => unlisten?.());
  
  async function refresh() {
    status = await invoke('check_ai_status');
    catalog = await invoke('list_models');
  }
  
  async function download(id: string) {
    downloading[id] = 0;
    try {
      await invoke('download_model', { modelId: id });
      downloading[id] = -1;
      await refresh();
    } catch (e: any) {
      alert(`Ошибка: ${e}`);
      downloading[id] = -2;
    }
  }
  
  async function activate(id: string) {
    try {
      await invoke('set_ai_model', { modelId: id });
      await refresh();
    } catch (e: any) { alert(`Ошибка: ${e}`); }
  }
  
  async function remove(id: string) {
    if (!confirm('Удалить модель?')) return;
    await invoke('delete_model', { modelId: id });
    await refresh();
  }
  
  function isDownloaded(id: string) {
    return status?.downloaded?.some((m: any) => m.id === id);
  }
</script>

<div class="p-8 max-w-4xl">
  <h1 class="text-3xl font-bold mb-2">🐾 AI Модель</h1>
  <p class="text-gray-400 mb-6">Poros использует локальный AI. Модель скачивается один раз, потом работает оффлайн.</p>
  
  <div class="bg-poros-panel rounded-2xl p-6 mb-6">
    <div class="flex items-center gap-3 mb-4">
      <Bot size={32} class="text-poros-primary" />
      <div>
        <h2 class="text-xl font-bold">Текущая модель</h2>
        {#if status?.loaded}
          <p class="text-sm text-green-400 mt-1">✅ Активна: {status.current_model}</p>
        {:else}
          <p class="text-sm text-yellow-400 mt-1">⚠️ Модель не загружена</p>
        {/if}
      </div>
    </div>
    {#if status}
      <p class="text-xs text-gray-500">📁 {status.models_dir}</p>
      <p class="text-xs text-gray-500">💾 Занято: {status.total_size_mb} МБ</p>
    {/if}
  </div>
  
  <h2 class="text-xl font-bold mb-4">Доступные модели</h2>
  
  <div class="space-y-3">
    {#each catalog as model}
      {@const downloaded = isDownloaded(model.id)}
      {@const isActive = status?.current_model === model.id}
      {@const dl = downloading[model.id]}
      {@const downloadingNow = dl !== undefined && dl >= 0}
      
      <div class="bg-poros-panel rounded-xl p-4">
        <div class="flex items-start justify-between gap-4">
          <div class="flex-1">
            <h3 class="font-bold">{model.name}</h3>
            <p class="text-sm text-gray-400 mt-1">{model.description}</p>
            <p class="text-xs text-gray-500 mt-2">📦 {model.size_mb} МБ • Минимум RAM: {model.min_ram_gb} ГБ</p>
            <p class="text-xs text-poros-accent">💡 {model.recommended_for}</p>
            
            {#if downloadingNow}
              <div class="mt-3">
                <div class="bg-gray-700 rounded-full h-2 overflow-hidden">
                  <div class="bg-poros-primary h-full transition-all" style="width: {dl}%"></div>
                </div>
                <p class="text-xs text-gray-400 mt-1">📥 Скачивание... {dl.toFixed(0)}%</p>
              </div>
            {/if}
          </div>
          
          <div class="flex flex-col gap-2 flex-shrink-0">
            {#if isActive}
              <span class="px-3 py-2 bg-green-600/20 text-green-400 rounded-lg text-sm flex items-center gap-1">
                <Check size={16}/> Активна
              </span>
            {:else if downloaded}
              <button on:click={() => activate(model.id)}
                class="px-3 py-2 bg-poros-primary rounded-lg hover:bg-poros-primary/80 text-sm">
                Использовать
              </button>
              <button on:click={() => remove(model.id)}
                class="px-3 py-2 bg-red-900/30 text-red-400 rounded-lg hover:bg-red-900/50 text-sm flex items-center gap-1">
                <Trash2 size={14}/> Удалить
              </button>
            {:else if !downloadingNow}
              <button on:click={() => download(model.id)}
                class="px-3 py-2 bg-poros-primary rounded-lg hover:bg-poros-primary/80 text-sm flex items-center gap-1">
                <Download size={14}/> Скачать
              </button>
            {:else}
              <button disabled
                class="px-3 py-2 bg-gray-700 rounded-lg text-sm flex items-center gap-1">
                <Loader2 size={14} class="animate-spin"/> Скачивание
              </button>
            {/if}
          </div>
        </div>
      </div>
    {/each}
  </div>
  
  <div class="mt-6 p-4 bg-blue-900/20 border border-blue-700 rounded-xl text-sm text-gray-300">
    💡 <b>Какую выбрать?</b><br>
    • 2-4 ГБ RAM → <b>Qwen 2.5 1.5B</b> (быстрая, 1.1 ГБ)<br>
    • 4-8 ГБ RAM → <b>Phi-3 Mini</b> (умнее, 2.3 ГБ)<br>
    • 8+ ГБ RAM → <b>Llama 3.2 3B</b> (качественные ответы, 2 ГБ)
  </div>
</div>
