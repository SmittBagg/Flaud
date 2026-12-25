<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import Sidebar from "$lib/components/Sidebar.svelte";
  import { marked } from "marked";
  import DOMPurify from "dompurify";

  // Available sections in the application.
  type Page = "chat" | "models" | "knowledge" | "monitoring" | "settings";

  // The main page controls which section is currently displayed.
  let activePage = $state<Page>("chat");

  // Called when the user selects an item in the sidebar.
  function navigateTo(page: string) {
    activePage = page as Page;
  }

  // Describes the GPU information returned by Rust.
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

  // CPU monitoring state.
  let cpuUsage = $state<number | null>(null);
  let cpuError = $state<string | null>(null);

  // GPU monitoring state.
  let gpuInfo = $state<GpuInfo | null>(null);
  let gpuError = $state<string | null>(null);

  // RAM monitoring state.
  let ramInfo = $state<RamInfo | null>(null);
  let ramError = $state<string | null>(null);

  // Requests CPU usage from our Rust backend.
  async function getCpuUsage() {
    try {
      cpuError = null;
      cpuUsage = await invoke<number>("get_cpu_usage");
    } catch (error) {
      cpuError = String(error);
    }
  }

  // Requests GPU information from our Rust backend.
  async function getGpuInfo() {
    try {
      gpuError = null;
      gpuInfo = await invoke<GpuInfo>("get_gpu_info");
    } catch (error) {
      gpuError = String(error);
    }
  }

  // Requests RAM information from our Rust backend.
  async function getRamInfo() {
    try {
      ramError = null;
      ramInfo = await invoke<RamInfo>("get_ram_info");
    } catch (error) {
      ramError = String(error);
    }
  }

  // Only monitor hardware while the Monitoring page is active.
  $effect(() => {
    if (activePage !== "monitoring") {
      return;
    }

    // Get initial readings when Monitoring opens.
    getCpuUsage();
    getGpuInfo();
    getRamInfo();

    // Refresh hardware readings every second.
    const interval = setInterval(() => {
      getCpuUsage();
      getGpuInfo();
      getRamInfo();
    }, 1000);

    // Stop monitoring when the user leaves the page.
    return () => clearInterval(interval);
  });

  // Represents one message in the conversation.
  interface ChatMessage {
    role: "user" | "assistant";
    content: string;
  }

  // Stores all messages displayed in the chat window.
  let messages = $state<ChatMessage[]>([]);

  // Stores the text currently being typed.
  let messageInput = $state("");

  // Tracks whether Qwen is generating a response.
  let isSending = $state(false);

  // Stores errors returned by Ollama.
  let chatError = $state<string | null>(null);

  // Sends a message to our local Qwen model.
  async function sendMessage() {
    const message = messageInput.trim();

    // Don't send empty messages or duplicate requests.
    if (!message || isSending) return;

    // Display the user's message immediately.
    messages.push({
      role: "user",
      content: message
    });

    // Clear the input and show that Qwen is working.
    messageInput = "";
    isSending = true;
    chatError = null;

    try {
      // Send the message to our Rust backend.
      const response = await invoke<string>("chat_with_ollama", {
        message
      });

      // Add Qwen's response to the conversation.
      messages.push({
        role: "assistant",
        content: response
      });
    } catch (error) {
      chatError = String(error);
    } finally {
      // Allow another message to be sent.
      isSending = false;
    }
  }

  // Safely converts Qwen's Markdown response into formatted HTML.
  function formatResponse(content: string): string {
    const html = marked.parse(content, {
      breaks: true,
      gfm: true
    });

    // Prevent unsafe HTML from being inserted into the page.
    return DOMPurify.sanitize(html as string);
  }
</script>

<div class="app-shell">
  <!-- Sidebar receives the current page and navigation callback. -->
  <Sidebar
    activePage={activePage}
    onNavigate={navigateTo}
  />

  <!-- Main content changes based on the selected section. -->
  <main class="main-content">

    {#if activePage === "chat"}
      <!-- LOCAL AI CHAT -->
      <section class="chat-page">

        <header class="chat-header">
          <div>
            <h1>AI Chat</h1>
            <p>Chat with your local AI models</p>
          </div>
        </header>

        <!-- Conversation history. -->
        <div class="chat-messages">

          {#if messages.length === 0}
            <div class="empty-chat">
              <h2>What can I help you with?</h2>
              <p>
                You're chatting privately with your local Qwen model.
              </p>
            </div>
          {/if}

          <!-- Display each message in the conversation. -->
          {#each messages as message}
            <div
              class="message"
              class:user-message={message.role === "user"}
            >
              <span class="message-role">
                {message.role === "user" ? "You" : "Qwen"}
              </span>

              <div class="message-content">
                {#if message.role === "assistant"}
                  {@html formatResponse(message.content)}
                {:else}
                  {message.content}
                {/if}
              </div>
            </div>
          {/each}

          <!-- Show a loading indicator while Qwen responds. -->
          {#if isSending}
            <div class="message">
              <span class="message-role">Qwen</span>
              <div class="message-content typing">
                Thinking...
              </div>
            </div>
          {/if}

          <!-- Display any errors returned by Ollama. -->
          {#if chatError}
            <p class="error">{chatError}</p>
          {/if}

        </div>

        <!-- Message input and send button. -->
        <form
          class="chat-input-area"
          onsubmit={(event) => {
            event.preventDefault();
            sendMessage();
          }}
        >
         <textarea
            bind:value={messageInput}
            placeholder="Message Qwen..."
            rows="2"
            disabled={isSending}
            onkeydown={(event) => {
              if (event.key === "Enter" && !event.shiftKey) {
                event.preventDefault();
                sendMessage();
              }
            }}
          ></textarea>
          <span class="model-label">Qwen 3 · 8B</span>
          <button
            type="submit"
            disabled={isSending || !messageInput.trim()}
          >
            {isSending ? "Sending..." : "Send"}
          </button>
        </form>

      </section>

    {:else if activePage === "models"}
      <!-- MODEL MANAGEMENT PLACEHOLDER -->
      <section class="placeholder-page">
        <p class="eyebrow">WORKSPACE</p>
        <h1>Models</h1>
        <p>Manage, download, and select your local AI models.</p>
      </section>

    {:else if activePage === "knowledge"}
      <!-- KNOWLEDGE BASE PLACEHOLDER -->
      <section class="placeholder-page">
        <p class="eyebrow">WORKSPACE</p>
        <h1>Knowledge</h1>
        <p>Connect documents and local files to your AI.</p>
      </section>

    {:else if activePage === "settings"}
      <!-- SETTINGS PLACEHOLDER -->
      <section class="placeholder-page">
        <p class="eyebrow">PREFERENCES</p>
        <h1>Settings</h1>
        <p>Configure Ollama and your application preferences.</p>
      </section>

    {:else if activePage === "monitoring"}
      <!-- HARDWARE MONITORING DASHBOARD -->
      <div class="container">

        <header class="dashboard-header">
          <div>
            <h1>System Monitoring</h1>
            <p>Hardware performance and resource usage</p>
          </div>

          <span class="status-indicator">System Online</span>
        </header>

        <div class="monitor-grid">

          <!-- CPU CARD -->
          <section class="monitor-card">
            <h2>Processor</h2>

            {#if cpuUsage !== null}
              <div class="usage-reading">
                <span class="cpu-value">
                  {cpuUsage.toFixed(1)}%
                </span>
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
                <span class="cpu-value">
                  {gpuInfo.utilization.toFixed(1)}%
                </span>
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
                  <strong>
                    {gpuInfo.fan_speed !== null
                      ? `${gpuInfo.fan_speed}%`
                      : "N/A"}
                  </strong>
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
                <span class="cpu-value">
                  {ramInfo.utilization.toFixed(1)}%
                </span>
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
                  <strong>
                    {(ramInfo.used_memory / 1024 ** 3).toFixed(2)} GB
                  </strong>
                </div>

                <div class="metric-row">
                  <span>Total</span>
                  <strong>
                    {(ramInfo.total_memory / 1024 ** 3).toFixed(2)} GB
                  </strong>
                </div>

                <div class="metric-row">
                  <span>Available</span>
                  <strong>
                    {(ramInfo.available_memory / 1024 ** 3).toFixed(2)} GB
                  </strong>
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
      </div>
    {/if}

  </main>
</div>

<style>
  /* GLOBAL APPLICATION APPEARANCE */
  :global(body) {
    margin: 0;
    font-family: Inter, Arial, sans-serif;
    color: #f1f5f9;

    /* Layered background for the liquid-glass theme. */
    background:
      radial-gradient(
        ellipse at 15% 10%,
        rgba(55, 90, 150, 0.16),
        transparent 45%
      ),
      radial-gradient(
        ellipse at 85% 85%,
        rgba(100, 65, 150, 0.12),
        transparent 45%
      ),
      #0b0e14;

    min-height: 100vh;
  }

  /* Places the sidebar and content next to each other. */
  .app-shell {
    display: flex;
    min-height: 100vh;
  }

  /* Main content fills the space beside the sidebar. */
  .main-content {
    flex: 1;
    min-width: 0;
  }

  /* PLACEHOLDER PAGES */

  .placeholder-page {
    padding: 55px 50px;
  }

  .placeholder-page h1 {
    margin: 10px 0;
    font-size: 30px;
  }

  .placeholder-page p:not(.eyebrow) {
    color: #8993a4;
    font-size: 14px;
  }

  .eyebrow {
    color: #75b5ff;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 1.5px;
  }

  /* AI CHAT LAYOUT */

  .chat-page {
    height: 100vh;
    display: flex;
    flex-direction: column;
    box-sizing: border-box;
    padding: 30px 45px;
  }

  /* Chat title and selected model. */
  .chat-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-bottom: 22px;
    border-bottom: 1px solid #303746;
  }

  .chat-header h1 {
    margin: 0;
    font-size: 25px;
  }

  .chat-header p {
    margin: 6px 0 0;
    color: #8993a4;
    font-size: 13px;
  }

  .model-label {
    background: #263449;
    color: #75b5ff;
    padding: 9px 13px;
    border-radius: 8px;
    font-size: 12px;
  }

  /* Scrollable conversation area. */
  .chat-messages {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 30px 0;
  }

  .empty-chat {
    text-align: center;
    margin: 100px auto 0;
  }

  .empty-chat h2 {
    font-size: 24px;
  }

  .empty-chat p {
    color: #8993a4;
    font-size: 14px;
  }

  /* Individual messages. */
  .message {
    max-width: 850px;
    margin: 0 auto 28px;
  }

  .message-role {
    display: block;
    margin-bottom: 9px;
    color: #75b5ff;
    font-size: 12px;
    font-weight: 700;
  }

  /* Markdown response formatting */
.message-content h1,
.message-content h2,
.message-content h3 {
  color: #f1f5f9;
  margin: 24px 0 12px;
  line-height: 1.3;
}

.message-content p {
  margin: 0 0 14px;
}

.message-content ul,
.message-content ol {
  padding-left: 24px;
  margin: 12px 0;
}

.message-content li {
  margin-bottom: 6px;
}

.message-content pre {
  background: rgba(10, 14, 22, 0.75);
  border: 1px solid rgba(255, 255, 255, 0.1);
  border-radius: 12px;
  padding: 16px;
  overflow-x: auto;
  margin: 16px 0;
}

.message-content code {
  font-family: "JetBrains Mono", monospace;
  font-size: 0.9em;
}

.message-content :not(pre) > code {
  background: rgba(255, 255, 255, 0.1);
  padding: 3px 6px;
  border-radius: 5px;
}

.message-content pre code {
  background: transparent;
  padding: 0;
}

.message-content blockquote {
  border-left: 3px solid #75b5ff;
  margin: 16px 0;
  padding-left: 14px;
  color: #aab4c4;
}

  /* Keep your messages clean, without a surrounding box. */
  .user-message {
    background: transparent;
    border: none;
    border-radius: 0;
    padding: 0;
  }

  .user-message .message-role {
    color: #aab4c4;
  }

  .typing {
    color: #8993a4;
  }

  /* Message input area. */
  .chat-input-area {
  display: flex;
  gap: 12px;
  max-width: 900px;
  width: 100%;
  margin: 0 auto;
  padding: 15px;
  box-sizing: border-box;

  /* Translucent glass surface */
  background: linear-gradient(
    145deg,
    rgba(255, 255, 255, 0.10),
    rgba(255, 255, 255, 0.025)
  );

  /* Fine glass-like border */
  border: 1px solid rgba(255, 255, 255, 0.14);
  border-top-color: rgba(255, 255, 255, 0.24);
  border-radius: 20px;

  /* Frosted glass blur */
  backdrop-filter: blur(24px) saturate(160%);
  -webkit-backdrop-filter: blur(24px) saturate(160%);

  /* Depth and subtle reflected light */
  box-shadow:
    0 12px 40px rgba(0, 0, 0, 0.28),
    inset 0 1px 0 rgba(255, 255, 255, 0.10),
    inset 0 -1px 0 rgba(255, 255, 255, 0.03);
}

  .chat-input-area textarea {
    flex: 1;
    resize: none;
    border: none;
    outline: none;
    background: transparent;
    color: #f1f5f9;
    font: inherit;
    font-size: 14px;
    padding: 10px;
  }

  .chat-input-area button {
    align-self: center;
    padding: 11px 22px;
    border: 1px solid rgba(255, 255, 255, 0.15);
    border-radius: 14px;
    background: rgba(75, 140, 220, 0.8);
    color: white;
    font: inherit;
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
    transition: background 0.2s ease, transform 0.2s ease;
  }

  .chat-input-area button:hover:not(:disabled) {
    background: rgba(95, 160, 240, 0.95);
    transform: translateY(-1px);
  }

  .chat-input-area button:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  /* MONITORING DASHBOARD */

  .container {
    min-height: 100vh;
    padding: 35px 45px;
    box-sizing: border-box;
  }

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

  .status-indicator {
    color: #4ade80;
    background: #163326;
    border: 1px solid #245b3b;
    padding: 8px 14px;
    border-radius: 20px;
    font-size: 12px;
  }

  .monitor-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    align-items: start;
    gap: 20px;
    max-width: 1250px;
    margin: 0 auto;
  }

  .monitor-card {
    background: #1b1f29;
    border: 1px solid #303746;
    border-radius: 14px;
    padding: 25px;
    min-width: 0;
    box-sizing: border-box;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.2);
  }

  .monitor-card h2 {
    font-size: 17px;
    font-weight: 600;
    margin: 0 0 22px;
    color: #dce4ef;
  }

  .hardware-name {
    font-size: 12px;
    color: #8993a4;
    margin: -12px 0 20px;
  }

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

  .utilization-track {
    width: 100%;
    height: 9px;
    background: #303746;
    border-radius: 20px;
    overflow: hidden;
    margin-bottom: 25px;
  }

  .utilization-fill {
    height: 100%;
    background: #60a5fa;
    border-radius: 20px;
    transition: width 0.5s ease;
  }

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

  /* Error messages. */
  .error {
    color: #ff6b6b;
    overflow-wrap: anywhere;
  }

  /* RESPONSIVE LAYOUT */

  @media (max-width: 1100px) {
    .monitor-grid {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }

  @media (max-width: 700px) {
    .container {
      padding: 25px 16px;
    }

    .monitor-grid {
      grid-template-columns: 1fr;
    }

    .dashboard-header {
      align-items: flex-start;
      gap: 15px;
    }

    .placeholder-page {
      padding: 35px 22px;
    }

    .chat-page {
  height: 100vh;
  display: flex;
  flex-direction: column;
  box-sizing: border-box;
  padding: 30px 45px;

  /* Visible ambient lighting behind the glass UI. */
  background-color: #0b0e16;
  background-image:
    radial-gradient(
      ellipse at 10% 15%,
      rgba(35, 115, 220, 0.32) 0%,
      transparent 50%
    ),
    radial-gradient(
      ellipse at 85% 80%,
      rgba(135, 65, 210, 0.28) 0%,
      transparent 50%
    ),
    radial-gradient(
      ellipse at 50% 50%,
      rgba(35, 65, 110, 0.16) 0%,
      transparent 65%
    );
}
  }
</style>
