import './style.css';
import {
  clearBigModelCredentials,
  fetchQuotaSnapshot,
  getCredentialStatus,
  saveBigModelCredentials,
} from './api';
import { formatResetTime, usageTone } from './format';
import type { CredentialStatus, CredentialsInput, LoadState, QuotaSnapshot } from './types';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { LogicalSize } from '@tauri-apps/api/dpi';

const REFRESH_INTERVAL_MS = 60_000;
const CARD_SIZE = new LogicalSize(240, 160);
const SETTINGS_SIZE = new LogicalSize(260, 320);

interface AppViewState {
  loadState: LoadState;
  snapshot: QuotaSnapshot | null;
  error: string;
  credentialStatus: CredentialStatus | null;
  settingsOpen: boolean;
  refreshTimer: number | null;
  currentMetricIndex: number;
}

const state: AppViewState = {
  loadState: 'idle',
  snapshot: null,
  error: '',
  credentialStatus: null,
  settingsOpen: false,
  refreshTimer: null,
  currentMetricIndex: 0,
};

const app = document.querySelector<HTMLDivElement>('#app')!;

app.addEventListener('mousedown', (e: MouseEvent) => {
  if (e.buttons !== 1) return;
  const target = e.target as HTMLElement;
  if (target.closest('button, input, textarea, select')) return;
  void getCurrentWindow().startDragging().catch(console.error);
});

boot();

async function resizeWindow(settingsOpen: boolean): Promise<void> {
  await getCurrentWindow().setSize(settingsOpen ? SETTINGS_SIZE : CARD_SIZE);
}

async function boot(): Promise<void> {
  render();
  try {
    state.credentialStatus = await getCredentialStatus();
    if (!hasCompleteCredentials(state.credentialStatus)) {
      state.loadState = 'needs_credentials';
      state.settingsOpen = true;
      await resizeWindow(true);
      render();
      return;
    }
    await refreshQuota();
    startAutoRefresh();
  } catch (error) {
    state.loadState = 'error';
    state.error = readableError(error);
    render();
  }
}

function startAutoRefresh(): void {
  if (state.refreshTimer !== null) {
    window.clearInterval(state.refreshTimer);
  }
  state.refreshTimer = window.setInterval(() => {
    void refreshQuota({ keepPreviousData: true });
  }, REFRESH_INTERVAL_MS);
}

async function refreshQuota(options: { keepPreviousData?: boolean } = {}): Promise<void> {
  state.loadState = options.keepPreviousData && state.snapshot ? 'ready' : 'loading';
  state.error = '';
  render();

  try {
    state.snapshot = await fetchQuotaSnapshot();
    state.loadState = 'ready';
  } catch (error) {
    state.error = readableError(error);
    state.loadState = state.snapshot ? 'ready' : 'error';
  }

  render();
}

function render(): void {
  app.innerHTML = `
    <section class="card" data-tauri-drag-region>
      <div class="top-bar" data-tauri-drag-region>
        <span class="title" data-tauri-drag-region>Coding Plan</span>
        <div class="actions">
          <button class="icon-button" id="refreshButton" title="刷新">&#x21BB;</button>
          <button class="icon-button" id="settingsButton" title="设置">&#x2699;</button>
        </div>
      </div>
      ${renderBody()}
    </section>
  `;

  app.querySelector<HTMLButtonElement>('#refreshButton')?.addEventListener('click', () => {
    void refreshQuota({ keepPreviousData: true });
  });
  app.querySelector<HTMLButtonElement>('#settingsButton')?.addEventListener('click', () => {
    state.settingsOpen = !state.settingsOpen;
    void resizeWindow(state.settingsOpen);
    render();
  });
  app.querySelector<HTMLButtonElement>('#prevButton')?.addEventListener('click', () => {
    navigateMetric(-1);
  });
  app.querySelector<HTMLButtonElement>('#nextButton')?.addEventListener('click', () => {
    navigateMetric(1);
  });
  app.querySelector<HTMLFormElement>('#credentialsForm')?.addEventListener('submit', handleCredentialSubmit);
  app.querySelector<HTMLButtonElement>('#clearCredentialsButton')?.addEventListener('click', () => {
    void handleClearCredentials();
  });
}

function navigateMetric(delta: number): void {
  if (!state.snapshot) return;
  const len = state.snapshot.metrics.length;
  state.currentMetricIndex = (state.currentMetricIndex + delta + len) % len;
  render();
}

function renderBody(): string {
  if (state.settingsOpen) {
    return renderSettings();
  }

  if (state.error && !state.snapshot) {
    return `<p class="status status-error">${escapeHtml(state.error)}</p>`;
  }

  if (state.snapshot && state.snapshot.metrics.length > 0) {
    const idx = Math.min(state.currentMetricIndex, state.snapshot.metrics.length - 1);
    const metric = state.snapshot.metrics[idx];
    const tone = usageTone(metric.percentage);
    const pct = Math.min(metric.percentage, 100);

    return `
      <div class="metric-view">
        <div class="metric-label">${escapeHtml(metric.label)}</div>
        <div class="metric-pct tone-${tone}">${metric.percentage}%</div>
        <div class="progress-track">
          <div class="progress-fill tone-${tone}" style="width: ${pct}%"></div>
        </div>
      </div>
      <div class="bottom-bar">
        <span class="reset-time">重置: ${formatResetTime(metric)}</span>
        ${state.snapshot.metrics.length > 1 ? `
          <div class="nav-buttons">
            <button class="nav-button" id="prevButton" title="上一个">&#x25C0;</button>
            <button class="nav-button" id="nextButton" title="下一个">&#x25B6;</button>
          </div>
        ` : ''}
      </div>
      ${state.error ? `<p class="status status-error" style="font-size:10px;margin-top:4px">${escapeHtml(state.error)}</p>` : ''}
    `;
  }

  if (state.loadState === 'loading') {
    return `<p class="status">...</p>`;
  }

  return '';
}

function renderSettings(): string {
  return `
    <form class="settings" id="credentialsForm">
      <label>
        <span>Cookie</span>
        <textarea name="cookie" rows="3" autocomplete="off" spellcheck="false"></textarea>
      </label>
      <label>
        <span>Authorization</span>
        <input name="authorization" type="password" autocomplete="off" spellcheck="false" />
      </label>
      <label>
        <span>User-Agent</span>
        <input name="userAgent" type="text" autocomplete="off" spellcheck="false" />
      </label>
      <div class="settings-actions">
        <button type="submit">保存</button>
        <button type="button" id="clearCredentialsButton">清除</button>
      </div>
    </form>
  `;
}

async function handleCredentialSubmit(event: SubmitEvent): Promise<void> {
  event.preventDefault();
  const form = event.currentTarget as HTMLFormElement;
  const data = new FormData(form);
  const input: CredentialsInput = {
    cookie: String(data.get('cookie') ?? ''),
    authorization: String(data.get('authorization') ?? ''),
    userAgent: String(data.get('userAgent') ?? ''),
  };

  try {
    state.credentialStatus = await saveBigModelCredentials(input);
    state.settingsOpen = false;
    await resizeWindow(false);
    await refreshQuota();
    startAutoRefresh();
  } catch (error) {
    state.error = readableError(error);
    state.loadState = 'needs_credentials';
    render();
  }
}

async function handleClearCredentials(): Promise<void> {
  try {
    state.credentialStatus = await clearBigModelCredentials();
    state.snapshot = null;
    state.loadState = 'needs_credentials';
    state.settingsOpen = true;
    await resizeWindow(true);
    render();
  } catch (error) {
    state.error = readableError(error);
    render();
  }
}

function hasCompleteCredentials(status: CredentialStatus): boolean {
  return status.hasCookie && status.hasAuthorization && status.hasUserAgent;
}

function readableError(error: unknown): string {
  if (typeof error === 'string') return error;
  if (error instanceof Error) return error.message;
  return '刷新失败';
}

function escapeHtml(value: string): string {
  return value
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
    .replaceAll("'", '&#039;');
}
