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

  // Describes the RAM information returned by Rust.
  interface RamInfo {
    total_memory: number;
    used_memory: number;
    available_memory: number;
    utilization: number;
  }

  // CPU state goes here.
  let cpuUsage = $state<number | null>(null);
  let cpuError = $state<string | null>(null);

  // GPU state goes here.
  let gpuInfo = $state<GpuInfo | null>(null);
  let gpuError = $state<string | null>(null);

  // Stores the latest RAM information from Rust.
  let ramInfo = $state<RamInfo | null>(null);

  // Stores RAM-specific errors.
  let ramError = $state<string | null>(null);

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

  // Requests RAM information from our Rust backend.
  async function getRamInfo() {
    try {
      // Clear any previous RAM errors.
      ramError = null;

      // Ask Rust to retrieve the system memory readings.
      ramInfo = await invoke<RamInfo>("get_ram_info");
    } catch (error) {
      // Save the error so we can display it.
      ramError = String(error);
    }
  }

  // Runs when the page first appears.
  onMount(() => {
    // Get the first CPU, GPU, and RAM readings immediately.
    getCpuUsage();
    getGpuInfo();
    getRamInfo();

    // Refresh all three readings every second.
    const interval = setInterval(() => {
      getCpuUsage();
      getGpuInfo();
      getRamInfo();
    }, 1000);

    // Stop the timer when we leave this page.
    return () => clearInterval(interval);
  });
</script>



<main class="container">
  <header class="dashboard-header">
    <div>
      <h1>Flaud</h1>
      <p>System Performance Monitor</p>
    </div>
    <span class="status-indicator">System Online</span>
  </header>

  <div class="monitor-grid">

    <!-- CPU CARD -->
    <section class="monitor-card">
      <h2>Processor</h2>

      {#if cpuUsage !== null}
        <div class="usage-reading">
          <span class="cpu-value">{cpuUsage.toFixed(1)}%</span>
          <span class="usage-label">Utilization</span>
        </div>

        <div class="utilization-track">
          <div
            class="utilization-fill"
            style={`width: ${Math.min(100, Math.max(0, cpuUsage))}%`}
          ></div>
        </div>
      {:else}
        <p>Waiting for CPU data...</p>
      {/if}

      {#if cpuError}
        <p class="error">{cpuError}</p>
      {/if}
    </section>

    <!-- GPU CARD -->
    <section class="monitor-card">
      <h2>Graphics</h2>

      {#if gpuInfo !== null}
        <p class="hardware-name">{gpuInfo.name}</p>

        <div class="usage-reading">
          <span class="cpu-value">{gpuInfo.utilization.toFixed(1)}%</span>
          <span class="usage-label">Utilization</span>
        </div>

        <div class="utilization-track">
          <div
            class="utilization-fill"
            style={`width: ${Math.min(100, Math.max(0, gpuInfo.utilization))}%`}
          ></div>
        </div>

        <div class="metric-list">
          <div class="metric-row">
            <span>Temperature</span>
            <strong>{gpuInfo.temperature.toFixed(1)}°C</strong>
          </div>

          <div class="metric-row">
            <span>Power</span>
            <strong>{gpuInfo.power_draw.toFixed(1)} W</strong>
          </div>

          <div class="metric-row">
            <span>VRAM</span>
            <strong>
              {(gpuInfo.memory_used / 1024).toFixed(2)} /
              {(gpuInfo.memory_total / 1024).toFixed(2)} GB
            </strong>
          </div>

          <div class="metric-row">
            <span>Fan Speed</span>
            <strong>{gpuInfo.fan_speed !== null ? `${gpuInfo.fan_speed}%` : "N/A"}</strong>
          </div>
        </div>
      {:else}
        <p>Waiting for GPU data...</p>
      {/if}

      {#if gpuError}
        <p class="error">{gpuError}</p>
      {/if}
    </section>

    <!-- RAM CARD -->
    <section class="monitor-card">
      <h2>Memory</h2>

      {#if ramInfo !== null}
        <div class="usage-reading">
          <span class="cpu-value">{ramInfo.utilization.toFixed(1)}%</span>
          <span class="usage-label">Utilization</span>
        </div>

        <div class="utilization-track">
          <div
            class="utilization-fill"
            style={`width: ${Math.min(100, Math.max(0, ramInfo.utilization))}%`}
          ></div>
        </div>

        <div class="metric-list">
          <div class="metric-row">
            <span>Used</span>
            <strong>{(ramInfo.used_memory / 1024 ** 3).toFixed(2)} GB</strong>
          </div>

          <div class="metric-row">
            <span>Total</span>
            <strong>{(ramInfo.total_memory / 1024 ** 3).toFixed(2)} GB</strong>
          </div>

          <div class="metric-row">
            <span>Available</span>
            <strong>{(ramInfo.available_memory / 1024 ** 3).toFixed(2)} GB</strong>
          </div>
        </div>
      {:else}
        <p>Waiting for RAM data...</p>
      {/if}

      {#if ramError}
        <p class="error">{ramError}</p>
      {/if}
    </section>

  </div>
</main>



<style>
/* Overall application appearance */

:global(body) {
  margin: 0;
  font-family: Inter, Arial, sans-serif;
  color: #f1f5f9;
  background: #111318;
}

/* Main dashboard */
.container {
  min-height: 100vh;
  padding: 35px 45px;
  box-sizing: border-box;
}

/* Dashboard header */
.dashboard-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  max-width: 1250px;
  margin: 0 auto 35px;
}

.dashboard-header h1 {
  font-size: 30px;
  margin: 0;
  letter-spacing: -1px;
}

.dashboard-header p {
  color: #8993a4;
  margin: 6px 0 0;
  font-size: 14px;
}

/* Online status indicator */
.status-indicator {
  color: #4ade80;
  background: #163326;
  border: 1px solid #245b3b;
  padding: 8px 14px;
  border-radius: 20px;
  font-size: 12px;
}

/* Hardware card layout */
.monitor-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  align-items: start;
  gap: 20px;
  max-width: 1250px;
  margin: 0 auto;
}

/* Individual hardware cards */
.monitor-card {
  background: #1b1f29;
  border: 1px solid #303746;
  border-radius: 14px;
  padding: 25px;
  min-width: 0;
  box-sizing: border-box;
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.2);
}

/* Card titles */
.monitor-card h2 {
  font-size: 17px;
  font-weight: 600;
  margin: 0 0 22px;
  color: #dce4ef;
}

/* Hardware model name */
.hardware-name {
  font-size: 12px;
  color: #8993a4;
  margin: -12px 0 20px;
}

/* Large utilization reading */
.usage-reading {
  display: flex;
  flex-direction: column;
  gap: 4px;
  margin-bottom: 18px;
}

.cpu-value {
  font-size: 46px;
  font-weight: 700;
  letter-spacing: -2px;
  color: #f8fafc;
}

.usage-label {
  font-size: 12px;
  color: #8993a4;
}

/* Utilization progress bar background */
.utilization-track {
  width: 100%;
  height: 9px;
  background: #303746;
  border-radius: 20px;
  overflow: hidden;
  margin-bottom: 25px;
}

/* Actual utilization level */
.utilization-fill {
  height: 100%;
  background: #60a5fa;
  border-radius: 20px;
  transition: width 0.5s ease;
}

/* Hardware detail rows */
.metric-list {
  display: flex;
  flex-direction: column;
  gap: 15px;
  border-top: 1px solid #303746;
  padding-top: 20px;
}

.metric-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
  font-size: 13px;
}

.metric-row span {
  color: #8993a4;
}

.metric-row strong {
  color: #e2e8f0;
  font-weight: 600;
  text-align: right;
}

/* Error messages */
.error {
  color: #ff6b6b;
  overflow-wrap: anywhere;
}

/* Responsive layout */
@media (max-width: 950px) {
  .monitor-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media (max-width: 650px) {
  .container {
    padding: 25px 16px;
  }

  .monitor-grid {
    grid-template-columns: 1fr;
  }

  .dashboard-header h1 {
    font-size: 25px;
  }
}

</style>
