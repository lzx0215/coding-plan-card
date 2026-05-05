import './style.css';
import {
  clearBigModelCredentials,
  fetchQuotaSnapshot,
  getCredentialStatus,
  saveBigModelCredentials,
} from './api';
import { formatFetchedAt, formatResetTime, metricSubtitle, usageTone } from './format';
import type { CredentialStatus, CredentialsInput, LoadState, QuotaSnapshot } from './types';

const REFRESH_INTERVAL_MS = 60_000;

interface AppViewState {
  loadState: LoadState;
  snapshot: QuotaSnapshot | null;
  error: string;
  credentialStatus: CredentialStatus | null;
  settingsOpen: boolean;
  refreshTimer: number | null;
}

const state: AppViewState = {
  loadState: 'idle',
  snapshot: null,
  error: '',
  credentialStatus: null,
  settingsOpen: false,
  refreshTimer: null,
};

const app = document.querySelector<HTMLDivElement>('#app')!;

boot();

async function boot(): Promise<void> {
  render();
  try {
    state.credentialStatus = await getCredentialStatus();
    if (!hasCompleteCredentials(state.credentialStatus)) {
      state.loadState = 'needs_credentials';
      state.settingsOpen = true;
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
    <section class="card" aria-label="智谱 Coding Plan 桌面卡片">
      <header class="card-header" data-tauri-drag-region>
        <div data-tauri-drag-region>
          <p class="eyebrow" data-tauri-drag-region>智谱 BigModel</p>
          <h1 data-tauri-drag-region>Coding Plan</h1>
        </div>
        <div class="actions">
          <button class="icon-button" id="refreshButton" title="刷新额度" aria-label="刷新额度">&#x21BB;</button>
          <button class="icon-button" id="settingsButton" title="设置凭据" aria-label="设置凭据">&#x2699;</button>
        </div>
      </header>
      ${renderBody()}
    </section>
  `;

  app.querySelector<HTMLButtonElement>('#refreshButton')?.addEventListener('click', () => {
    void refreshQuota({ keepPreviousData: true });
  });
  app.querySelector<HTMLButtonElement>('#settingsButton')?.addEventListener('click', () => {
    state.settingsOpen = !state.settingsOpen;
    render();
  });
  app.querySelector<HTMLFormElement>('#credentialsForm')?.addEventListener('submit', handleCredentialSubmit);
  app.querySelector<HTMLButtonElement>('#clearCredentialsButton')?.addEventListener('click', () => {
    void handleClearCredentials();
  });
}

function renderBody(): string {
  const status = renderStatus();
  const metrics = state.snapshot ? renderMetrics(state.snapshot) : renderEmptyMetrics();
  const settings = state.settingsOpen ? renderSettings() : '';
  return `
    ${status}
    ${metrics}
    ${settings}
  `;
}

function renderStatus(): string {
  if (state.loadState === 'loading') {
    return `<p class="status">正在刷新额度</p>`;
  }

  if (state.error) {
    return `<p class="status status-error">${escapeHtml(state.error)}</p>`;
  }

  if (state.snapshot) {
    return `
      <div class="meta-row">
        <span>套餐 ${escapeHtml(state.snapshot.level)}</span>
        <span>更新于 ${formatFetchedAt(state.snapshot.fetchedAt)}</span>
      </div>
    `;
  }

  if (state.loadState === 'needs_credentials') {
    return `<p class="status status-error">请先填写 Cookie、Authorization 和 User-Agent</p>`;
  }

  return `<p class="status">等待初始化</p>`;
}

function renderMetrics(snapshot: QuotaSnapshot): string {
  return `
    <div class="metrics">
      ${snapshot.metrics.map(renderMetric).join('')}
    </div>
  `;
}

function renderMetric(metric: QuotaSnapshot['metrics'][number]): string {
  const tone = usageTone(metric.percentage);
  return `
    <article class="metric metric-${tone}">
      <div class="metric-top">
        <h2>${escapeHtml(metric.label)}</h2>
        <strong>${metric.percentage}<span>%</span></strong>
      </div>
      <div class="bar" aria-label="${escapeHtml(metric.label)} ${metric.percentage}% 已使用">
        <span style="width: ${Math.min(Math.max(metric.percentage, 0), 100)}%"></span>
      </div>
      <div class="metric-bottom">
        <span>${escapeHtml(metricSubtitle(metric))}</span>
        <span>重置 ${formatResetTime(metric)}</span>
      </div>
    </article>
  `;
}

function renderEmptyMetrics(): string {
  return `
    <div class="metrics">
      <article class="metric skeleton"></article>
      <article class="metric skeleton"></article>
      <article class="metric skeleton"></article>
    </div>
  `;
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
        <button type="submit">保存并刷新</button>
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
