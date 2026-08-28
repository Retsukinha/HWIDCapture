import { invoke } from "@tauri-apps/api/core";
import { save } from "@tauri-apps/plugin-dialog";
import "./styles.css";

type HwidReport = {
  capturedAt: string;
  hwid: string;
  computerName: string;
  machineGuid: string;
  systemUuid: string;
  biosSerial: string;
  baseboardSerial: string;
  processorId: string;
  systemDrive: string;
  volumeSerial: string;
  operatingSystem: string;
};

const app = document.querySelector<HTMLDivElement>("#app")!;

app.innerHTML = `
  <main class="shell">
    <header class="hero">
      <div class="brand-mark" aria-hidden="true">
        <svg viewBox="0 0 64 64" role="img">
          <path d="M32 5 53 14v15c0 14-8.7 24.9-21 30C19.7 53.9 11 43 11 29V14L32 5Z" />
          <path class="chip" d="M24 23h16v16H24zM28 27h8v8h-8z" />
        </svg>
      </div>
      <div>
        <p class="eyebrow">IDENTIFICAÇÃO LOCAL</p>
        <h1>HWID Capture</h1>
        <p class="subtitle">Gere uma impressão digital desta máquina com transparência e controle.</p>
      </div>
      <span class="local-badge"><i></i> 100% local</span>
    </header>

    <section class="privacy-note">
      <span class="privacy-icon">i</span>
      <div>
        <strong>Seus dados não saem deste computador</strong>
        <p>A captura só acontece ao clicar no botão. O aplicativo não possui conexão com servidores nem telemetria.</p>
      </div>
    </section>

    <section id="empty-state" class="empty-state">
      <div class="scanner" aria-hidden="true"><span></span></div>
      <h2>Pronto para identificar esta máquina</h2>
      <p>Serão lidos identificadores do Windows, placa-mãe, BIOS, processador e unidade do sistema.</p>
      <button id="capture-button" class="primary-button">
        <span>Capturar HWID</span>
      </button>
      <small>Normalmente não requer permissões de administrador.</small>
    </section>

    <section id="result-state" class="result-state hidden">
      <div class="hwid-panel">
        <div>
          <p class="label">HWID COMPOSTO · SHA-256</p>
          <code id="hwid-value"></code>
        </div>
        <button id="copy-button" class="icon-button" title="Copiar HWID">Copiar</button>
      </div>

      <div class="section-heading">
        <div>
          <h2>Identificadores capturados</h2>
          <p id="captured-at"></p>
        </div>
        <button id="toggle-details" class="text-button">Ocultar valores</button>
      </div>

      <div id="details-grid" class="details-grid"></div>

      <div class="actions">
        <button id="refresh-button" class="secondary-button">Capturar novamente</button>
        <button id="export-button" class="primary-button compact">Exportar relatório JSON</button>
      </div>
      <p class="change-warning">O HWID pode mudar após troca de hardware, formatação da unidade ou reinstalação do Windows.</p>
    </section>

    <div id="status" class="status hidden" role="status" aria-live="polite"></div>
    <footer>HWID Capture 1.0.0 · Nenhum dado é transmitido</footer>
  </main>
`;

const emptyState = document.querySelector<HTMLElement>("#empty-state")!;
const resultState = document.querySelector<HTMLElement>("#result-state")!;
const captureButton = document.querySelector<HTMLButtonElement>("#capture-button")!;
const refreshButton = document.querySelector<HTMLButtonElement>("#refresh-button")!;
const copyButton = document.querySelector<HTMLButtonElement>("#copy-button")!;
const exportButton = document.querySelector<HTMLButtonElement>("#export-button")!;
const toggleDetails = document.querySelector<HTMLButtonElement>("#toggle-details")!;
const hwidValue = document.querySelector<HTMLElement>("#hwid-value")!;
const capturedAt = document.querySelector<HTMLElement>("#captured-at")!;
const detailsGrid = document.querySelector<HTMLElement>("#details-grid")!;
const status = document.querySelector<HTMLElement>("#status")!;

let currentReport: HwidReport | null = null;
let detailsVisible = true;
let statusTimer: number | undefined;

const detailFields: Array<[keyof HwidReport, string]> = [
  ["computerName", "Nome do computador"],
  ["systemUuid", "UUID do sistema"],
  ["biosSerial", "Número de série da BIOS"],
  ["baseboardSerial", "Número da placa-mãe"],
  ["processorId", "ID do processador"],
  ["machineGuid", "MachineGuid do Windows"],
  ["volumeSerial", "Serial da unidade do sistema"],
  ["operatingSystem", "Sistema operacional"]
];

function showStatus(message: string, kind: "success" | "error" = "success") {
  window.clearTimeout(statusTimer);
  status.textContent = message;
  status.className = `status ${kind}`;
  statusTimer = window.setTimeout(() => status.classList.add("hidden"), 4200);
}

function masked(value: string) {
  if (!value || value === "Não disponível") return value;
  if (value.length <= 8) return "••••••••";
  return `${value.slice(0, 4)}${"•".repeat(Math.min(16, value.length - 8))}${value.slice(-4)}`;
}

function renderDetails() {
  if (!currentReport) return;
  detailsGrid.classList.toggle("masked", !detailsVisible);
  detailsGrid.innerHTML = detailFields.map(([key, label]) => {
    const rawValue = currentReport![key];
    const value = detailsVisible ? rawValue : masked(rawValue);
    const extra = key === "volumeSerial" ? ` · ${currentReport!.systemDrive}` : "";
    return `<article class="detail-card"><p>${label}${extra}</p><code title="${escapeHtml(rawValue)}">${escapeHtml(value)}</code></article>`;
  }).join("");
  toggleDetails.textContent = detailsVisible ? "Ocultar valores" : "Mostrar valores";
}

function escapeHtml(value: string) {
  return value.replace(/[&<>'"]/g, (character) => ({
    "&": "&amp;", "<": "&lt;", ">": "&gt;", "'": "&#39;", '"': "&quot;"
  })[character]!);
}

async function capture() {
  captureButton.disabled = true;
  refreshButton.disabled = true;
  captureButton.innerHTML = `<span class="button-spinner"></span><span>Lendo identificadores...</span>`;
  try {
    currentReport = await invoke<HwidReport>("capture_hwid");
    hwidValue.textContent = currentReport.hwid;
    capturedAt.textContent = `Capturado em ${new Date(currentReport.capturedAt).toLocaleString("pt-BR")}`;
    detailsVisible = true;
    renderDetails();
    emptyState.classList.add("hidden");
    resultState.classList.remove("hidden");
    showStatus("HWID capturado com sucesso.");
  } catch (error) {
    showStatus(String(error), "error");
  } finally {
    captureButton.disabled = false;
    refreshButton.disabled = false;
    captureButton.innerHTML = `<span>Capturar HWID</span>`;
  }
}

async function copyText(text: string) {
  try {
    await navigator.clipboard.writeText(text);
  } catch {
    const area = document.createElement("textarea");
    area.value = text;
    area.style.position = "fixed";
    area.style.opacity = "0";
    document.body.append(area);
    area.select();
    document.execCommand("copy");
    area.remove();
  }
}

captureButton.addEventListener("click", capture);
refreshButton.addEventListener("click", capture);
copyButton.addEventListener("click", async () => {
  if (!currentReport) return;
  await copyText(currentReport.hwid);
  showStatus("HWID copiado para a área de transferência.");
});

toggleDetails.addEventListener("click", () => {
  detailsVisible = !detailsVisible;
  renderDetails();
});

exportButton.addEventListener("click", async () => {
  if (!currentReport) return;
  try {
    const filename = `HWID-${currentReport.computerName || "computador"}.json`.replace(/[\\/:*?"<>|]/g, "-");
    const path = await save({
      title: "Salvar relatório de HWID",
      defaultPath: filename,
      filters: [{ name: "Relatório JSON", extensions: ["json"] }]
    });
    if (!path) return;
    await invoke("save_report", {
      path,
      content: JSON.stringify(currentReport, null, 2)
    });
    showStatus("Relatório salvo com sucesso.");
  } catch (error) {
    showStatus(`Não foi possível salvar: ${String(error)}`, "error");
  }
});
