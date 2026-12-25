<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";

  // Describes the GPU data Rust sends to Svelte.
  interface GpuInfo {
    name: string;
    utilization: number;
    temperature: number;
    memory_used: number;
    memory_total: number;
    power_draw: number;
    fan_speed: number | null;
}

  // CPU state goes here.
  let cpuUsage = $state<number | null>(null);
  let cpuError = $state<string | null>(null);

  // GPU state goes here.
  let gpuInfo = $state<GpuInfo | null>(null);
  let gpuError = $state<string | null>(null);

  let name = $state("");
  let greetMsg = $state("");

  async function greet(event: Event) {
    event.preventDefault();
    // Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
    greetMsg = await invoke("greet", { name });
  }

  async function getCpuUsage() {
    try {
      cpuError = null;

      // invoke() calls the rust command and waits for its response.
      cpuUsage = await invoke<number>("get_cpu_usage");
    } catch (error) {
      // if rust returns and error, save it so we can display it
      cpuError = String(error);
    }
  }

  // Requests GPU information from our Rust backend.
  async function getGpuInfo() {
    try {
      // Clear any previous GPU errors.
      gpuError = null;

      // Ask Rust to run nvidia-smi and return GPU information.
      gpuInfo = await invoke<GpuInfo>("get_gpu_info");
  } catch (error) {
      // Save the error so we can display it on the dashboard.
      gpuError = String(error);
  }
}

  // Runs when the page first appears.
  onMount(() => {
    // Get the first CPU and GPU readings immediately.
    getCpuUsage();
    getGpuInfo();

    // Refresh both readings every second.
    const interval = setInterval(() => {
      getCpuUsage();
      getGpuInfo();
  }, 1000);

    // Stop the timer when we leave this page.
    return () => clearInterval(interval);
});
</script>

<main class="container">
  <h1>Flaud System Monitor</h1>

  <!-- Holds our CPU and GPU cards side by side. -->
  <div class="monitor-grid">

    <!-- CPU monitoring card -->
    <section class="monitor-card">
      <h2>CPU Usage</h2>

      {#if cpuUsage !== null}
        <p class="cpu-value">{cpuUsage.toFixed(1)}%</p>
      {:else}
        <p>Waiting for CPU data...</p>
      {/if}

      {#if cpuError}
        <p class="error">{cpuError}</p>
      {/if}
    </section>

    <!-- GPU monitoring card -->
    <section class="monitor-card">
      <h2>GPU Usage</h2>

      {#if gpuInfo !== null}
        <h3>{gpuInfo.name}</h3>

        <p class="cpu-value">{gpuInfo.utilization.toFixed(1)}%</p>
        <p>GPU Utilization</p>

        <p>Temperature: {gpuInfo.temperature.toFixed(1)}°C</p>
        <p>Power: {gpuInfo.power_draw.toFixed(1)} W</p>

        <p>
          VRAM: {(gpuInfo.memory_used / 1024).toFixed(2)} /
          {(gpuInfo.memory_total / 1024).toFixed(2)} GB
        </p>

        <p>
          Fan Speed: {gpuInfo.fan_speed !== null
            ? `${gpuInfo.fan_speed}%`
            : "Unavailable"}
        </p>
      {:else}
        <p>Waiting for GPU data...</p>
      {/if}

      {#if gpuError}
        <p class="error">{gpuError}</p>
      {/if}
    </section>

  </div>
</main>

<style>
/* Overall application appearance */
:global(body) {
  margin: 0;
  font-family: Arial, sans-serif;
  color: #ffffff;
  background-color: #15171c;
}

/* Main dashboard container */
.container {
  min-height: 100vh;
  padding: 40px;
  box-sizing: border-box;
}

/* Dashboard heading */
h1 {
  text-align: center;
  margin-bottom: 40px;
}

/* CPU and GPU cards sit side by side */
.monitor-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 24px;
  max-width: 1000px;
  margin: 0 auto;
}

/* Monitoring cards */
.monitor-card {
  background: #252932;
  padding: 30px;
  border-radius: 12px;
  text-align: center;
}

/* Large percentage readings */
.cpu-value {
  font-size: 48px;
  font-weight: bold;
  margin: 20px 0;
}

/* Error messages */
.error {
  color: #ff6b6b;
}

/* Stack cards on smaller windows */
@media (max-width: 650px) {
  .monitor-grid {
    grid-template-columns: 1fr;
  }
}
</style>
