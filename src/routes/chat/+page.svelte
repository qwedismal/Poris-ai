<script lang="ts">
  import { invoke } from '@tauri-apps/api/tauri';
  import { listen } from '@tauri-apps/api/event';
  import { Send, Bot, User, AlertCircle, Sparkles } from 'lucide-svelte';
  import { marked } from 'marked';
  import { onMount, onDestroy } from 'svelte';
  
  type Msg = { role: 'user' | 'ai', content: string };
  
  let messages: Msg[] = [{ role: 'ai', content: 'Привет! 🐾 Я **Poros** — твой AI-помощник по оптимизации ПК. Я вижу систему и подскажу конкретные команды. Расскажи, что тормозит?' }];
  let input = '';
  let loading = false;
  let aiStatus: any = null;
  let unlisten: any;
  
  onMount(async () => {
    aiStatus = await invoke('check_ai_status');
  });
  
  onDestroy(() => unlisten?.());
  
  async function send() {
    if (!input.trim() || loading) return;
    const q = input;
    messages = [...messages, { role: 'user', content: q }];
    input = '';
    loading = true;
    
    try {
      const response: string = await invoke('ask_poros', { question: q });
      messages = [...messages, { role: 'ai', content: response }];
      setTimeout(() => {
        const el = document.getElementById('msgs');
        if (el) el.scrollTop = el.scrollHeight;
      }, 50);
    } catch (e: any) {
      messages = [...messages, { role: 'ai', content: `❌ ${e}` }];
    } finally {
      loading = false;
    }
  }
  
  function copy(t: string) { navigator.clipboard.writeText(t); }
  
  function extractCommands(text: string): string[] {
    const re = /Команда:\s*`?([^`\n]+?)`?(?:\n|$)/gi;
    const out: string[] = [];
    let m;
    while ((m = re.exec(text)) !== null) out.push(m[1].trim());
    return out;
  }
  
  async function runCmd(cmd: string) {
    if (!confirm(`Выполнить?\n\n${cmd}`)) return;
    try {
      const r = await invoke('execute_command', { command: cmd });
      alert(r || 'Готово');
    } catch (e: any) { alert(`Ошибка: ${e}`); }
  }
</script>

<div class="flex flex-col h-full">
  <header class="p-4 border-b border-gray-800 flex items-center justify-between">
    <div class="flex items-center gap-3">
      <Sparkles class="text-poros-primary" />
      <div>
        <h1 class="text-xl font-bold">🐾 Poros AI</h1>
        <p class="text-xs text-gray-500">Локальный AI-ассистент</p>
      </div>
    </div>
    {#if aiStatus}
      <div class="flex items-center gap-2 text-sm">
        <span class="w-2 h-2 rounded-full" class:bg-green-500={aiStatus.loaded} class:bg-yellow-500={!aiStatus.loaded}></span>
        <span class="text-gray-400">
          {aiStatus.loaded ? aiStatus.current_model : 'Модель не загружена'}
        </span>
      </div>
    {/if}
  </header>
  
  <div id="msgs" class="flex-1 overflow-y-auto p-4 space-y-4">
    {#each messages as msg}
      <div class="flex gap-3" class:justify-end={msg.role === 'user'}>
        {#if msg.role === 'ai'}
          <div class="w-8 h-8 rounded-full bg-poros-primary flex items-center justify-center flex-shrink-0">
            <Bot size={18} />
          </div>
        {/if}
        <div class="max-w-[80%] rounded-2xl p-4"
          class:bg-poros-primary={msg.role === 'user'}
          class:bg-poros-panel={msg.role === 'ai'}>
          <div class="prose prose-invert prose-sm max-w-none">
            {@html marked.parse(msg.content)}
          </div>
          {#if msg.role === 'ai'}
            {@const cmds = extractCommands(msg.content)}
            {#if cmds.length > 0}
              <div class="mt-3 pt-3 border-t border-gray-700 space-y-1">
                {#each cmds as cmd}
                  <div class="flex items-center gap-2 text-xs">
                    <code class="bg-black/30 px-2 py-1 rounded flex-1 overflow-x-auto whitespace-nowrap">{cmd}</code>
                    <button on:click={() => copy(cmd)} class="px-2 py-1 hover:bg-white/10 rounded">📋</button>
                    <button on:click={() => runCmd(cmd)} class="px-2 py-1 hover:bg-white/10 rounded">▶️</button>
                  </div>
                {/each}
              </div>
            {/if}
            <button on:click={() => copy(msg.content)} class="text-xs text-gray-500 hover:text-gray-300 mt-2">📋 Скопировать</button>
          {/if}
        </div>
        {#if msg.role === 'user'}
          <div class="w-8 h-8 rounded-full bg-gray-700 flex items-center justify-center flex-shrink-0">
            <User size={18} />
          </div>
        {/if}
      </div>
    {/each}
    
    {#if loading}
      <div class="flex gap-3">
        <div class="w-8 h-8 rounded-full bg-poros-primary flex items-center justify-center">
          <Bot size={18} />
        </div>
        <div class="bg-poros-panel rounded-2xl p-4">
          <div class="flex gap-1">
            <span class="w-2 h-2 bg-gray-400 rounded-full animate-bounce"></span>
            <span class="w-2 h-2 bg-gray-400 rounded-full animate-bounce" style="animation-delay: 0.1s"></span>
            <span class="w-2 h-2 bg-gray-400 rounded-full animate-bounce" style="animation-delay: 0.2s"></span>
          </div>
        </div>
      </div>
    {/if}
  </div>
  
  {#if aiStatus && !aiStatus.loaded}
    <div class="mx-4 mb-2 p-3 bg-yellow-900/30 border border-yellow-700 rounded-lg flex items-center gap-2">
      <AlertCircle size={20} />
      <div class="text-sm">
        🐾 AI модель не скачана. Открой <a href="/settings" class="underline font-bold">Настройки → AI Модель</a> и скачай её.
      </div>
    </div>
  {/if}
  
  <form on:submit|preventDefault={send} class="p-4 border-t border-gray-800 flex gap-2">
    <input
      bind:value={input}
      placeholder="Например: тормозит в кс2"
      class="flex-1 bg-poros-panel rounded-xl px-4 py-3 outline-none focus:ring-2 ring-poros-primary"
      disabled={loading}
    />
    <button type="submit" disabled={loading || !input.trim()}
      class="bg-poros-primary hover:bg-poros-primary/80 disabled:opacity-50 rounded-xl px-6">
      <Send size={20} />
    </button>
  </form>
</div>
