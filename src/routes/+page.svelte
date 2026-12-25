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

  <section class="monitor-card">
    <h2>CPU Usage</h2>

    {#if cpuUsage !== null}
      <!-- Display the CPU percentage once we have a reading. -->
      <p class="cpu-value">{cpuUsage.toFixed(1)}%</p>
    {:else}
      <!-- Show this before the first reading. -->
      <p>Waiting for CPU data...</p>
    {/if}

    <!-- Display any error returned by Rust. -->
    {#if cpuError}
      <p class="error">{cpuError}</p>
    {/if}
  </section>
</main>

<style>
/* Overall application appearance */
:root {
  font-family: Arial, sans-serif;
  color: #ffffff;
  background-color: #15171c;
}

/* Center the main content */
.container {
  min-height: 100vh;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
}

/* CPU information card */
.monitor-card {
  background: #252932;
  padding: 30px;
  border-radius: 12px;
  text-align: center;
  min-width: 250px;
}

/* Large CPU percentage */
.cpu-value {
  font-size: 48px;
  font-weight: bold;
}

/* Refresh button */
button {
  padding: 12px 20px;
  border: none;
  border-radius: 6px;
  cursor: pointer;
}

/* Error message */
.error {
  color: #ff6b6b;
}

</style>
