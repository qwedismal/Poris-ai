<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { invoke } from '@tauri-apps/api/tauri';
  import { Cpu, Activity, HardDrive } from 'lucide-svelte';
  
  let data: any = null;
  let interval: any;
  
  onMount(async () => {
    await refresh();
    interval = setInterval(refresh, 2000);
  });
  
  onDestroy(() => clearInterval(interval));
  
  async function refresh() {
    try {
      data = await invoke('get_full_diagnostics');
    } catch (e) { console.error(e); }
  }
</script>

<div class="p-8">
  <h1 class="text-3xl font-bold mb-6">📊 Монитор системы</h1>
  
  {#if data}
    <div class="grid grid-cols-3 gap-4 mb-6">
      <div class="bg-poros-panel rounded-xl p-6">
        <div class="flex items-center gap-2 text-gray-400 mb-3"><Cpu size={20}/><span>CPU</span></div>
        <div class="text-5xl font-bold mb-2">{data.snapshot.cpu.usage_percent.toFixed(0)}%</div>
        <div class="text-sm text-gray-400">{data.snapshot.cpu.name}</div>
        <div class="text-xs text-gray-500 mt-2">{data.snapshot.cpu.frequency_mhz} МГц • {data.snapshot.cpu.cores} ядер</div>
      </div>
      <div class="bg-poros-panel rounded-xl p-6">
        <div class="flex items-center gap-2 text-gray-400 mb-3"><Activity size={20}/><span>RAM</span></div>
        <div class="text-5xl font-bold mb-2">{data.snapshot.ram.percent.toFixed(0)}%</div>
        <div class="text-sm text-gray-400">{data.snapshot.ram.used_mb} / {data.snapshot.ram.total_mb} МБ</div>
        <div class="w-full bg-gray-700 rounded-full h-2 mt-3">
          <div class="bg-poros-primary h-full rounded-full" style="width: {data.snapshot.ram.percent}%"></div>
        </div>
      </div>
      <div class="bg-poros-panel rounded-xl p-6">
        <div class="flex items-center gap-2 text-gray-400 mb-3"><HardDrive size={20}/><span>Диск</span></div>
        <div class="text-5xl font-bold mb-2">{data.snapshot.disk.is_ssd ? 'SSD' : 'HDD'}</div>
        <div class="text-sm text-gray-400">{data.snapshot.disk.name || 'System'}</div>
      </div>
    </div>
    
    <h2 class="text-xl font-bold mb-3">📋 Топ процессов</h2>
    <div class="bg-poros-panel rounded-xl overflow-hidden">
      <table class="w-full text-sm">
        <thead class="bg-black/30">
          <tr>
            <th class="text-left p-3">Процесс</th>
            <th class="text-right p-3">CPU</th>
            <th class="text-right p-3">RAM</th>
            <th class="text-left p-3">Категория</th>
          </tr>
        </thead>
        <tbody>
          {#each data.snapshot.processes.slice(0, 15) as p}
            <tr class="border-t border-gray-800">
              <td class="p-3">{p.name}</td>
              <td class="p-3 text-right">{p.cpu_percent.toFixed(1)}%</td>
              <td class="p-3 text-right">{p.ram_mb} МБ</td>
              <td class="p-3 text-gray-400">{p.category}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {:else}
    <p class="text-gray-400">Загрузка...</p>
  {/if}
</div>
