<script lang="ts">
  // The parent page controls which section is currently selected.
  let { activePage, onNavigate } = $props<{
    activePage: string;
    onNavigate: (page: string) => void;
  }>();

  // All available sections in Flaud's sidebar.
  const navigationItems = [
    { id: "chat", label: "AI Chat", icon: "◈" },
    { id: "models", label: "Models", icon: "⬡" },
    { id: "knowledge", label: "Knowledge", icon: "▤" },
    { id: "monitoring", label: "Monitoring", icon: "⌁" },
    { id: "settings", label: "Settings", icon: "⚙" }
  ];
</script>

<aside class="sidebar">
  <div class="brand">
    <h1>Flaud</h1>
    <span>LOCAL AI</span>
  </div>

  <nav>
    <p class="nav-heading">WORKSPACE</p>

    {#each navigationItems as item}
      <button
        class:active={activePage === item.id}
        onclick={() => onNavigate(item.id)}
      >
        <span class="nav-icon">{item.icon}</span>
        <span>{item.label}</span>
      </button>
    {/each}
  </nav>

  <div class="sidebar-footer">
    <span class="status-dot"></span>
    <span>Local environment</span>
  </div>
</aside>

<style>
  /* Sidebar container */
  .sidebar {
    width: 230px;
    min-height: 100vh;
    box-sizing: border-box;
    padding: 28px 16px;
    background: #171a22;
    border-right: 1px solid #303746;
    display: flex;
    flex-direction: column;
  }

  .brand {
    padding: 0 12px;
    margin-bottom: 48px;
  }

  .brand h1 {
    margin: 0;
    font-size: 25px;
    color: #f1f5f9;
  }

  .brand span {
    display: block;
    margin-top: 5px;
    font-size: 10px;
    letter-spacing: 2px;
    color: #8993a4;
  }

  .nav-heading {
    padding: 0 12px;
    margin-bottom: 12px;
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 1.5px;
    color: #778195;
  }

  nav button {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px;
    margin-bottom: 5px;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: #aab4c4;
    text-align: left;
    font-size: 13px;
    cursor: pointer;
  }

  nav button:hover {
    background: #242a36;
    color: #ffffff;
  }

  nav button.active {
    background: #263449;
    color: #75b5ff;
  }

  .nav-icon {
    width: 18px;
    text-align: center;
    font-size: 17px;
  }

  .sidebar-footer {
    display: flex;
    align-items: center;
    gap: 9px;
    margin-top: auto;
    padding: 12px;
    font-size: 11px;
    color: #8993a4;
  }

  .status-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: #4ade80;
  }
</style>