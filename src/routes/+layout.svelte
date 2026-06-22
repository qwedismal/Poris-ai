<script lang="ts">
  import { page } from '$app/stores';
  import { Home, Activity, Sparkles, Wrench, Gamepad2, Trash2, Settings, Cpu } from 'lucide-svelte';
  import '../app.css';
  
  const nav = [
    { href: '/', label: 'Главная', icon: Home },
    { href: '/monitor', label: 'Монитор', icon: Activity },
    { href: '/chat', label: 'AI Poros', icon: Sparkles },
    { href: '/tweaks', label: 'Твики', icon: Wrench },
    { href: '/gameboost', label: 'Game Boost', icon: Gamepad2 },
    { href: '/cleaner', label: 'Очистка', icon: Trash2 },
    { href: '/settings', label: 'AI Модель', icon: Settings },
  ];
</script>

<div class="flex h-screen">
  <nav class="w-60 bg-poros-panel border-r border-gray-800 flex flex-col flex-shrink-0">
    <div class="p-4 border-b border-gray-800">
      <h1 class="text-2xl font-bold flex items-center gap-2">🐾 Poros AI</h1>
      <p class="text-xs text-gray-500 mt-1">Оптимизатор для слабых ПК</p>
    </div>
    <div class="flex-1 py-2">
      {#each nav as item}
        {@const Icon = item.icon}
        <a href={item.href}
          class="flex items-center gap-3 px-4 py-3 hover:bg-poros-primary/10 transition-colors"
          class:bg-poros-primary={$page.url.pathname === item.href}
          class:text-white={$page.url.pathname === item.href}>
          <Icon size={20} />
          <span>{item.label}</span>
        </a>
      {/each}
    </div>
    <div class="p-4 border-t border-gray-800 text-xs text-gray-500">v0.1.0</div>
  </nav>
  <main class="flex-1 overflow-auto">
    <slot />
  </main>
</div>
