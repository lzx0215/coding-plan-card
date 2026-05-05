export type QuotaMetricId = 'five_hour_tokens' | 'weekly_tokens' | 'monthly_mcp';

export interface QuotaMetric {
  id: QuotaMetricId;
  label: string;
  percentage: number;
  nextResetTime: number;
  usage?: number | null;
  currentValue?: number | null;
  remaining?: number | null;
}

export interface QuotaSnapshot {
  level: string;
  fetchedAt: number;
  metrics: QuotaMetric[];
}

export interface CredentialsInput {
  cookie: string;
  authorization: string;
  userAgent: string;
}

export interface CredentialStatus {
  hasCookie: boolean;
  hasAuthorization: boolean;
  hasUserAgent: boolean;
}

export type LoadState = 'idle' | 'loading' | 'ready' | 'needs_credentials' | 'error';
