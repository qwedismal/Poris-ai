<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/tauri';
  import { Cpu, Activity, HardDrive, Thermometer } from 'lucide-svelte';
  
  let data: any = null;
  let loading = true;
  
  onMount(async () => {
    try {
      data = await invoke('get_full_diagnostics');
    } catch (e) { console.error(e); }
    finally { loading = false; }
  });
  
  function color(s: number) {
    if (s >= 80) return 'text-green-400';
    if (s >= 60) return 'text-yellow-400';
    if (s >= 40) return 'text-orange-400';
    return 'text-red-400';
  }
</script>

<div class="p-8">
  <header class="mb-8">
    <h1 class="text-3xl font-bold">🐾 Добро пожаловать в Poros AI</h1>
    <p class="text-gray-400 mt-2">Умный оптимизатор для слабых ПК. Встроенный AI работает оффлайн.</p>
  </header>
  
  {#if loading}
    <div class="text-center py-12">
      <div class="inline-block animate-spin rounded-full h-12 w-12 border-4 border-poros-primary border-t-transparent"></div>
      <p class="mt-4 text-gray-400">Poros анализирует систему...</p>
    </div>
  {:else if data}
    <div class="bg-poros-panel rounded-2xl p-6 mb-6">
      <div class="flex items-center justify-between">
        <div>
          <h2 class="text-lg text-gray-400">Здоровье системы</h2>
          <p class="text-sm text-gray-500 mt-1">{data.diagnosis.summary}</p>
        </div>
        <div class="text-6xl font-bold {color(data.diagnosis.health_score)}">
          {data.diagnosis.health_score}
        </div>
      </div>
    </div>
    
    <div class="grid grid-cols-4 gap-4 mb-6">
      <div class="bg-poros-panel rounded-xl p-4">
        <div class="flex items-center gap-2 text-gray-400 mb-2"><Cpu size={18}/><span class="text-sm">CPU</span></div>
        <div class="text-3xl font-bold">{data.snapshot.cpu.usage_percent.toFixed(0)}%</div>
        <div class="text-xs text-gray-500 mt-1">{data.snapshot.cpu.frequency_mhz} МГц • {data.snapshot.cpu.cores} ядер</div>
      </div>
      <div class="bg-poros-panel rounded-xl p-4">
        <div class="flex items-center gap-2 text-gray-400 mb-2"><Activity size={18}/><span class="text-sm">RAM</span></div>
        <div class="text-3xl font-bold">{data.snapshot.ram.percent.toFixed(0)}%</div>
        <div class="text-xs text-gray-500 mt-1">{data.snapshot.ram.used_mb} / {data.snapshot.ram.total_mb} МБ</div>
      </div>
      <div class="bg-poros-panel rounded-xl p-4">
        <div class="flex items-center gap-2 text-gray-400 mb-2"><HardDrive size={18}/><span class="text-sm">Диск</span></div>
        <div class="text-3xl font-bold">{data.snapshot.disk.is_ssd ? 'SSD' : 'HDD'}</div>
        <div class="text-xs text-gray-500 mt-1">{data.snapshot.disk.is_ssd ? 'Быстро' : '⚠️ Может тормозить'}</div>
      </div>
      <div class="bg-poros-panel rounded-xl p-4">
        <div class="flex items-center gap-2 text-gray-400 mb-2"><Thermometer size={18}/><span class="text-sm">Температура</span></div>
        <div class="text-3xl font-bold">{data.snapshot.cpu.temperature_c?.toFixed(0) ?? '—'}°C</div>
        <div class="text-xs text-gray-500 mt-1">CPU</div>
      </div>
    </div>
    
    {#if data.diagnosis.issues.length > 0}
      <h2 class="text-xl font-bold mb-4">🔍 Найдено проблем: {data.diagnosis.issues.length}</h2>
      <div class="space-y-3">
        {#each data.diagnosis.issues as issue}
          <div class="bg-poros-panel rounded-xl p-4 border-l-4"
            class:border-red-500={issue.severity === 'critical'}
            class:border-orange-500={issue.severity === 'high'}
            class:border-yellow-500={issue.severity === 'medium'}>
            <h3 class="font-bold">{issue.title}</h3>
            <p class="text-sm text-gray-400 mt-1">{issue.description}</p>
            <p class="text-xs text-gray-500 mt-2">📊 {issue.evidence}</p>
          </div>
        {/each}
      </div>
    {:else}
      <div class="bg-green-900/20 border border-green-700 rounded-xl p-6 text-center">
        <p class="text-2xl">✅</p>
        <p class="mt-2 text-green-300">Всё отлично! Проблем не обнаружено.</p>
      </div>
    {/if}
    
    <div class="mt-8 p-4 bg-poros-panel rounded-xl text-sm text-gray-400">
      💡 <b>Совет:</b> Открой вкладку <a href="/chat" class="text-poros-primary underline">AI Poros</a> и спроси: <i>"тормозит в играх, что делать?"</i>
    </div>
  {/if}
</div>
